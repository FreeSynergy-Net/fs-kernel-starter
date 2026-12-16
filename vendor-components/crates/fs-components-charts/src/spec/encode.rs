//! The encoding channels, one object each.
//!
//! Pattern: Strategy + Registry – one unit struct per channel behind [`Encode`]; [`Channel`] is the small `Copy` handle. A new
//! channel is a new object, its handle constant, its `register` line and its field in [`Encoding`].

use std::fmt;
use std::sync::LazyLock;

use fs_kernel_registry::{Keyed, Registry};

use super::model::{ChannelDef, Encoding};
use crate::data::Invalid;
use crate::variants::{ranked, words};

/// Pattern: Strategy – one encoding channel: where it is stored and which properties it accepts. Order rule: `rank` gives
/// the place in the data cells and in messages, `reading_rank` the place in tooltips and the text alternative; the key
/// breaks a tie.
pub(crate) trait Encode: Keyed + fmt::Debug + Send + Sync {
    /// Place in the cells of a datum.
    fn rank(&self) -> u16;
    /// Place when a datum is read out.
    fn reading_rank(&self) -> u16;
    /// Its definition in an encoding.
    fn get<'e>(&self, e: &'e Encoding) -> Option<&'e ChannelDef>;
    /// Store its definition.
    fn put(&self, e: &mut Encoding, d: ChannelDef);
    /// A position: it has an axis, a scale, a stack, and can be sorted by.
    fn positional(&self) -> bool {
        false
    }
    /// It has a legend.
    fn has_legend(&self) -> bool {
        false
    }
    /// Its categories may be sorted by an axis.
    fn sorts_by_axis(&self) -> bool {
        true
    }
    /// Why a number cannot be drawn on this channel.
    fn refuses(&self, _value: f64) -> Option<Invalid> {
        None
    }
}

macro_rules! keyed {
    ($($variant:ident => $word:literal),+) => {$(
        #[derive(Debug)]
        struct $variant;
        impl Keyed for $variant {
            fn key(&self) -> &str {
                $word
            }
        }
    )+};
}

keyed!(X => "x", Y => "y", Color => "color", Theta => "theta");

impl Encode for X {
    fn rank(&self) -> u16 {
        10
    }
    fn reading_rank(&self) -> u16 {
        10
    }
    fn get<'e>(&self, e: &'e Encoding) -> Option<&'e ChannelDef> {
        e.x.as_ref()
    }
    fn put(&self, e: &mut Encoding, d: ChannelDef) {
        e.x = Some(d);
    }
    fn positional(&self) -> bool {
        true
    }
}

impl Encode for Y {
    fn rank(&self) -> u16 {
        20
    }
    fn reading_rank(&self) -> u16 {
        20
    }
    fn get<'e>(&self, e: &'e Encoding) -> Option<&'e ChannelDef> {
        e.y.as_ref()
    }
    fn put(&self, e: &mut Encoding, d: ChannelDef) {
        e.y = Some(d);
    }
    fn positional(&self) -> bool {
        true
    }
}

impl Encode for Color {
    fn rank(&self) -> u16 {
        30
    }
    fn reading_rank(&self) -> u16 {
        40
    }
    fn get<'e>(&self, e: &'e Encoding) -> Option<&'e ChannelDef> {
        e.color.as_ref()
    }
    fn put(&self, e: &mut Encoding, d: ChannelDef) {
        e.color = Some(d);
    }
    fn has_legend(&self) -> bool {
        true
    }
    fn sorts_by_axis(&self) -> bool {
        false
    }
}

impl Encode for Theta {
    fn rank(&self) -> u16 {
        40
    }
    fn reading_rank(&self) -> u16 {
        30
    }
    fn get<'e>(&self, e: &'e Encoding) -> Option<&'e ChannelDef> {
        e.theta.as_ref()
    }
    fn put(&self, e: &mut Encoding, d: ChannelDef) {
        e.theta = Some(d);
    }
    fn refuses(&self, value: f64) -> Option<Invalid> {
        (value < 0.0).then_some(Invalid::Negative)
    }
}

static CHANNELS: LazyLock<Registry<dyn Encode>> = LazyLock::new(|| {
    let mut r: Registry<dyn Encode> = Registry::new();
    let all: [Box<dyn Encode>; Channel::COUNT] =
        [Box::new(X), Box::new(Y), Box::new(Color), Box::new(Theta)];
    for channel in all {
        let taken = r.register(channel).is_err();
        debug_assert!(!taken, "two channels under one word");
    }
    r
});

static STORED: LazyLock<Vec<Channel>> = LazyLock::new(|| {
    ranked(&CHANNELS, Encode::rank)
        .into_iter()
        .map(Channel)
        .collect()
});

static READ: LazyLock<Vec<Channel>> = LazyLock::new(|| {
    ranked(&CHANNELS, Encode::reading_rank)
        .into_iter()
        .map(Channel)
        .collect()
});

/// A channel of the subset.
#[derive(Clone, Copy)]
pub struct Channel(&'static dyn Encode);

#[allow(non_upper_case_globals)]
impl Channel {
    /// Horizontal position.
    pub const X: Channel = Channel(&X);
    /// Vertical position.
    pub const Y: Channel = Channel(&Y);
    /// Series colour (nominal only).
    pub const Color: Channel = Channel(&Color);
    /// Angle of an arc.
    pub const Theta: Channel = Channel(&Theta);

    /// How many channels a datum has cells for.
    pub(crate) const COUNT: usize = 4;

    /// The name Vega-Lite uses.
    pub fn name(self) -> &'static str {
        self.0.key()
    }

    /// Position of the channel in [`crate::data::Datum::cells`].
    pub fn index(self) -> usize {
        STORED.iter().take_while(|&&c| c != self).count()
    }

    pub(crate) fn object(self) -> &'static dyn Encode {
        self.0
    }

    /// All channels, in the order of the data cells.
    pub(crate) fn all() -> &'static [Channel] {
        &STORED
    }

    /// All channels, in the order a datum is read out.
    pub(crate) fn reading() -> &'static [Channel] {
        &READ
    }

    /// The channel a spec names.
    pub(crate) fn named(word: &str) -> Option<Self> {
        CHANNELS.get(word).map(Channel)
    }

    /// The supported words, for messages.
    pub(crate) fn words() -> String {
        words(&ranked(&CHANNELS, Encode::rank))
    }
}

crate::variants::handle!(Channel);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cells_messages_and_reading_keep_their_orders() {
        let all = [Channel::X, Channel::Y, Channel::Color, Channel::Theta];
        assert_eq!(Channel::all(), all);
        assert_eq!(all.map(Channel::index), [0, 1, 2, 3]);
        assert_eq!(Channel::words(), "x, y, color, theta");
        assert_eq!(
            Channel::reading(),
            [Channel::X, Channel::Y, Channel::Theta, Channel::Color]
        );
        assert_eq!(format!("{:?}", Channel::Theta), "Theta");
    }
}
