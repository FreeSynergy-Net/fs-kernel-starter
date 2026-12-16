//! How wide the columns of `table` and `grid` are, so that no word is broken in the middle.
//!
//! Pattern: Value Object (made once from the words of the table, then asked per column). The arithmetic is the automatic table layout
//! of CSS 2.1 §17.5.2.2: a column needs its longest word and would like its longest line; room beyond the needs goes where the most
//! text is. The words of the records come before the words of the head: where not all fit, a head is cut first. Where even the words of
//! the records do not all fit, the narrow columns stay whole, the wide ones share what is left. A cut word ends in an ellipsis.

use blinc_theme::{SpacingToken, SpacingTokens, ThemeState};

use crate::list_view::{FONT_SIZE, fit_weighted, width_of};

/// The edge of the cursor of a grid cell (both sides, as its style sheet says it) and a little air.
const EDGE_AND_AIR: f32 = 6.0;
/// A column that is exactly as wide as its word must not cut it by the rounding of the sums.
const ROUNDING: f32 = 0.5;
/// The words are measured as the chosen row draws them (the heaviest of the body cells), so choosing a row breaks no word.
const WEIGHT: u16 = 600;

/// The widths of the columns of one table, in pixels.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Columns {
    widths: Vec<f32>,
    lead: f32,
    edges: f32,
}

impl Columns {
    /// The columns of a table with these heads and rows in `room` pixels; `lead` is what the first column keeps free beside its words
    /// (the mark of an actor), `0` for none.
    pub(crate) fn of<'a>(
        heads: impl Iterator<Item = &'a str>,
        rows: &[&[String]],
        lead: f32,
        room: f32,
    ) -> Self {
        let edges = cell_edges();
        let asks: Vec<Ask> = heads
            .enumerate()
            .map(|(c, head)| {
                let aside = edges + if c == 0 { lead } else { 0.0 };
                let cells = rows.iter().filter_map(|r| r.get(c)).map(String::as_str);
                Ask::of(head, cells).beside(aside)
            })
            .collect();
        let floors: Vec<f32> = asks.iter().map(|a| a.floor).collect();
        let needs: Vec<f32> = asks.iter().map(|a| a.need).collect();
        let wishes: Vec<f32> = asks.iter().map(|a| a.wish).collect();
        Self {
            widths: share(&floors, &needs, &wishes, room),
            lead,
            edges,
        }
    }

    /// The width of column `c`.
    pub(crate) fn width(&self, c: usize) -> f32 {
        self.widths.get(c).copied().unwrap_or_default()
    }

    /// `words` as column `c` shows them: every word that is wider than the column ends in an ellipsis; `marked` = a mark stands
    /// beside them.
    pub(crate) fn words(&self, c: usize, words: &str, marked: bool) -> String {
        let room = self.width(c) - if marked { self.lead } else { 0.0 };
        words
            .split('\n')
            .map(|line| {
                line.split_inclusive(breaks)
                    .map(|piece| {
                        let word = piece.trim_end_matches(breaks);
                        let cut =
                            fit_weighted(word, room - self.edges + ROUNDING, FONT_SIZE, WEIGHT);
                        cut + &piece[word.len()..]
                    })
                    .collect::<String>()
            })
            .collect::<Vec<_>>()
            .join("\n")
    }
}

/// What a cell takes beside its words: its padding left and right (`--space-3` in the style sheets of `table` and `grid`, from the
/// theme that is on) and the edge.
fn cell_edges() -> f32 {
    let token = SpacingToken::Space3;
    let padding = ThemeState::try_get().map_or_else(
        || SpacingTokens::default().get(token),
        |theme| theme.spacing_value(token),
    );
    2.0 * padding + EDGE_AND_AIR
}

/// Where a line may be broken: white space, but not the spaces that forbid it (Unicode line breaking, class GL). The ONE rule of
/// what a word is, for measuring and for cutting.
fn breaks(c: char) -> bool {
    c.is_whitespace() && !matches!(c, '\u{a0}' | '\u{2007}' | '\u{202f}')
}

/// What one column asks for: `floor` keeps the words of the records whole, `need` those of the head too, `wish` every line.
#[derive(Clone, Copy, Debug, Default)]
struct Ask {
    floor: f32,
    need: f32,
    wish: f32,
}

impl Ask {
    fn of<'a>(head: &str, cells: impl Iterator<Item = &'a str>) -> Self {
        let mut ask = Self::default();
        for line in cells.flat_map(str::lines) {
            ask.floor = ask.floor.max(longest_word(line));
            ask.wish = ask.wish.max(wide(line));
        }
        ask.need = ask.floor.max(longest_word(head));
        ask.wish = ask.wish.max(wide(head)).max(ask.need);
        ask
    }

    /// The same with `aside` pixels beside the words.
    fn beside(self, aside: f32) -> Self {
        Self {
            floor: self.floor + aside,
            need: self.need + aside,
            wish: self.wish + aside,
        }
    }
}

fn longest_word(line: &str) -> f32 {
    line.split(breaks).map(wide).fold(0.0, f32::max)
}

fn wide(text: &str) -> f32 {
    width_of(text, FONT_SIZE, WEIGHT)
}

/// `room` shared among columns with these floors, needs and wishes (one of each per column; floor <= need <= wish).
pub(crate) fn share(floors: &[f32], needs: &[f32], wishes: &[f32], room: f32) -> Vec<f32> {
    let [floor, need, wish]: [f32; 3] = [floors, needs, wishes].map(|w| w.iter().sum());
    if wish <= room {
        // what is left over goes where the most text is
        return wishes.iter().map(|w| w * room / wish.max(1.0)).collect();
    }
    if need <= room {
        return between(needs, wishes, (room - need) / (wish - need));
    }
    if floor <= room {
        return between(floors, needs, (room - floor) / (need - floor));
    }
    narrow_whole(floors, room)
}

/// The widths `part` (0 to 1) of the way from `low` to `high`.
fn between(low: &[f32], high: &[f32], part: f32) -> Vec<f32> {
    low.iter()
        .zip(high)
        .map(|(l, h)| l + (h - l) * part)
        .collect()
}

/// Not even the floors fit: the narrow columns stay whole, the wide ones share what is left.
fn narrow_whole(floors: &[f32], room: f32) -> Vec<f32> {
    let mut order: Vec<usize> = (0..floors.len()).collect();
    order.sort_by(|&a, &b| floors[a].total_cmp(&floors[b]));
    let mut widths = vec![0.0; floors.len()];
    #[allow(clippy::cast_precision_loss)]
    let (mut left, mut open) = (room, floors.len() as f32);
    for c in order {
        widths[c] = floors[c].min(left / open);
        left -= widths[c];
        open -= 1.0;
    }
    widths
}
