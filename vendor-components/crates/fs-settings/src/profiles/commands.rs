//! The write commands of the kind `Profile`: create, update, delete, `value.set`, import, restore, revert, rename.
//!
//! Pattern: Command (one method per command key) - each starts with [`ProfileStore::writing`], which asks
//! `refuse_profile_write` before anything is read or changed.

use fs_interfaces::module::{Context, Refusal, Value};
use fs_interfaces::object::Node;

use super::name::{missing, same, taken};
use super::store::ProfileStore;

impl ProfileStore {
    /// `profile.create`.
    ///
    /// # Errors
    /// `forbidden` (run, bot, shipped name, locked); `conflict`: the name is taken; `bad-arguments`; `unavailable`.
    pub async fn create(&self, who: &Context, subject: &str, new: Node) -> Result<(), Refusal> {
        let w = self.writing(who, subject).await?;
        w.open(&new.id)?;
        if w.stored(&new.id)?.is_some() {
            return Err(taken("a profile of that name exists"));
        }
        w.keep(new)
    }

    /// `profile.update`.
    ///
    /// # Errors
    /// As [`Self::create`]; `not-found`.
    pub async fn update(&self, who: &Context, subject: &str, new: Node) -> Result<(), Refusal> {
        let w = self.writing(who, subject).await?;
        w.open(&new.id)?;
        let old = w
            .stored(&new.id)?
            .ok_or_else(|| missing("no such profile"))?;
        let mut new = new;
        new.id = old.id;
        w.keep(new)
    }

    /// `profile.delete`.
    ///
    /// # Errors
    /// As [`Self::update`].
    pub async fn delete(&self, who: &Context, subject: &str, name: &str) -> Result<(), Refusal> {
        let w = self.writing(who, subject).await?;
        w.open(name)?;
        let old = w.stored(name)?.ok_or_else(|| missing("no such profile"))?;
        self.records.remove(w.known.key(), &old.id)
    }

    /// `value.set` on a profile: the values at `path` become `texts` (none = the path is gone).
    ///
    /// # Errors
    /// As [`Self::update`].
    pub async fn set_value(
        &self,
        who: &Context,
        subject: &str,
        name: &str,
        path: &str,
        texts: &[&str],
    ) -> Result<(), Refusal> {
        let w = self.writing(who, subject).await?;
        w.open(name)?;
        let mut node = w.stored(name)?.ok_or_else(|| missing("no such profile"))?;
        node.values.retain(|v| v.path != path);
        node.values
            .extend(texts.iter().map(|t| Value::new(path, t)));
        w.keep(node)
    }

    /// Import: every one is checked before the first is kept; a stored one of the same name is replaced.
    ///
    /// # Errors
    /// As [`Self::create`]; `conflict`: a name twice in the import.
    pub async fn import(
        &self,
        who: &Context,
        subject: &str,
        profiles: Vec<Node>,
    ) -> Result<(), Refusal> {
        let w = self.writing(who, subject).await?;
        let mut ready: Vec<Node> = Vec::with_capacity(profiles.len());
        for mut node in profiles {
            w.open(&node.id)?;
            if let Some(old) = w.stored(&node.id)? {
                node.id = old.id;
            }
            if ready.iter().any(|n| same(&n.id, &node.id)) {
                return Err(taken("a name is twice in the import"));
            }
            w.known.check(&node)?;
            ready.push(node);
        }
        ready.into_iter().try_for_each(|n| w.keep(n))
    }

    /// Restore: a deleted profile comes back as it last was (checked again).
    ///
    /// # Errors
    /// As [`Self::create`]; `not-found`: nothing to bring back.
    pub async fn restore(&self, who: &Context, subject: &str, name: &str) -> Result<(), Refusal> {
        let w = self.writing(who, subject).await?;
        w.open(name)?;
        if w.stored(name)?.is_some() {
            return Err(taken("the profile is there"));
        }
        let old = self.records.earlier(w.known.key(), name)?;
        w.keep(old.ok_or_else(|| missing("nothing to restore"))?)
    }

    /// Revert: the content before the last change (checked again).
    ///
    /// # Errors
    /// As [`Self::update`]; `not-found`: there is no content before.
    pub async fn revert(&self, who: &Context, subject: &str, name: &str) -> Result<(), Refusal> {
        let w = self.writing(who, subject).await?;
        w.open(name)?;
        let now = w.stored(name)?.ok_or_else(|| missing("no such profile"))?;
        let old = self.records.earlier(w.known.key(), &now.id)?;
        w.keep(old.ok_or_else(|| missing("nothing to revert to"))?)
    }

    /// `profile.rename`: the stored record `old` moves to the free name `new`. Also the way out for a stored record that a
    /// later shipped profile shadows: the only change that names a shipped name, and it never touches the shipped profile.
    ///
    /// # Errors
    /// As [`Self::create`]; `not-found`: no stored record `old`.
    pub async fn rename(
        &self,
        who: &Context,
        subject: &str,
        old: &str,
        new: &str,
    ) -> Result<(), Refusal> {
        let w = self.writing(who, subject).await?;
        w.open(new)?;
        w.unlocked(old)?;
        let node = w.stored(old)?.ok_or_else(|| missing("no such profile"))?;
        if w.stored(new)?.is_some() {
            return Err(taken("a profile of that name exists"));
        }
        let from = node.id.clone();
        let mut moved = node;
        new.clone_into(&mut moved.id);
        w.keep(moved)?;
        self.records.remove(w.known.key(), &from)
    }
}
