//! The old way to save (`key, value, target`) of [`Surface`] and [`Settings`].
//!
//! Pattern: Facade (Strangler Fig) – asks [`Surface::writable`] and writes only through [`Surface::save_writable`]; no
//! write of its own. Deleted when its callers are gone; `save_writable` takes over the name then.

use fs_kernel_decision::{Ruling, Why};
use fs_types::coded::Coded;

use crate::access::Surface;
use crate::codes::{SettingCode, keys};
use crate::layer::Target;
use crate::names::SettingKey;
use crate::setting_why::{DOES_NOT_FIT, NoRight, Refusing};
use crate::settings::{Change, Settings, active_id};
use crate::value::Value;
use crate::write_ask::{NewValue, WriteAsk};

impl Surface<'_> {
    /// The old way to save, a facade over [`Self::writable`] and [`Self::save_writable`]: `value` (`None` = reset) with
    /// one of the two buttons. [`Target::AllPrograms`] is [`WriteScope::Global`] and passes the same chain.
    ///
    /// # Errors
    /// `not-declared` (also: human-only and a bot); `no-right` (every bot, run and claimed actor); `locked`;
    /// `global-only`; `rules-not-known`; the kind's own code when `value` does not fit; the store's codes. Nothing changed then.
    pub fn save(
        &self,
        key: &SettingKey,
        value: Option<&Value>,
        target: Target,
    ) -> Result<Vec<Change>, Coded<SettingCode>> {
        let scope = target.scope(self.settings.program());
        let layer = scope.layer(active_id(&self.settings.store.index().0));
        // the old duty on top of the chain: a typed value fits as the type it is (a text is no yes/no)
        let typed = match (value, self.settings.catalog().get(key)) {
            (Some(v), Some(d)) => d.kind.read(key, layer, &v.to_raw()).map(|_| ()),
            _ => Ok(()),
        };
        let written = value.map(|v| v.to_raw().written());
        let change = written.as_ref().map_or(NewValue::Reset, NewValue::Set);
        match self.writable(&WriteAsk::change(key, &scope, change)) {
            Ruling::Yes(go) => {
                typed?;
                self.save_writable(go)
            }
            Ruling::No(reasons) => {
                // the first reason in the order of the chain
                let first = reasons.iter().next();
                Err(match first {
                    Some(why) if why.code() == DOES_NOT_FIT => typed
                        .err()
                        .unwrap_or_else(|| why.refusal(key).with_text(keys::LAYER, layer.as_str())),
                    Some(why) => why.refusal(key),
                    None => NoRight.refusal(key),
                })
            }
            Ruling::Nothing | Ruling::NotYet(_) => Err(Self::not_found(key)),
        }
    }
}

impl Settings {
    /// The old way to save: [`Surface::save`] of the person's own view ([`Surface::own`]).
    ///
    /// # Errors
    /// As [`Surface::save`].
    pub fn save(
        &self,
        key: &SettingKey,
        value: Option<&Value>,
        target: Target,
    ) -> Result<Vec<Change>, Coded<SettingCode>> {
        Surface::own(self).save(key, value, target)
    }
}
