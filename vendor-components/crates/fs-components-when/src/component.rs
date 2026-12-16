//! The block `when-input` on the component base (CV-3): a [`Primitive`] that draws ONE value of time and edits it through
//! the shared [`Draft`].
//!
//! Pattern: Adapter – the face made by the old path ([`crate::WhenInput::of`], kept as it is) stands behind the family
//! traits `ValueOnFlat` + `Edits`; the value kind's name finds its object in the same registry ([`crate::kinds`]), so no
//! `match` over the kinds is added. What is typed goes into the [`Draft`] (the one draft logic, `ValueKind::check` for the
//! problem); the states are kept by [`States`] and told from outside, never decided here: `hidden` draws nothing, `withheld`
//! says why and offers no input, anything else that forbids writing draws the stored value to read.

use std::marker::PhantomData;

use fs_components_core::flat::{FlatComponent, FlatCtx, MountedFlatValue, Primitive, ValueOnFlat};
use fs_components_form::component::{
    CommandSlot, Component, ComponentName, ComponentRole, Family, Serves, ShownValue,
};
use fs_types::TypeProblem;
use fs_types::contract_name::CheckedName;

use crate::input::WhenSetup;
use crate::kinds;
use crate::month::SmallMonth;

mod kind;
mod mounted;
mod typing;

use mounted::MountedWhen;

/// The block name in the catalog (the contract's word).
const BLOCK: &str = "when-input";
/// The role it serves (ADR 0066 §4).
const ROLE: &str = "input";

/// Pattern: Factory (catalog entry) – the `when-input` component for every value kind of time, with the small month `M`.
pub struct WhenComponent<M: SmallMonth> {
    name: ComponentName,
    serves: Vec<Serves>,
    setup: WhenSetup,
    month: PhantomData<fn() -> M>,
}

impl<M: SmallMonth + 'static> WhenComponent<M> {
    /// The component; each mounted input starts from `setup` (ids, look, words, today) with the shown value put in.
    ///
    /// # Errors
    /// A [`TypeProblem`] if the block or role word breaks the word rule (it cannot: they are contract words).
    pub fn new(setup: WhenSetup) -> Result<Self, TypeProblem> {
        let role = ComponentRole::parse(ROLE)?;
        let serves = kinds::registry::<M>()
            .iter()
            .filter_map(kinds::WhenKind::name)
            .map(|kind| Serves {
                kind,
                role: role.clone(),
            })
            .collect();
        Ok(Self {
            name: ComponentName::parse(BLOCK)?,
            serves,
            setup,
            month: PhantomData,
        })
    }
}

impl<M: SmallMonth + 'static> Component for WhenComponent<M> {
    fn name(&self) -> &ComponentName {
        &self.name
    }

    fn families(&self) -> &[Family] {
        &[Family::Flat]
    }

    fn serves(&self) -> &[Serves] {
        &self.serves
    }

    fn commands(&self) -> &[CommandSlot] {
        &[]
    }
}

impl<M: SmallMonth + 'static> FlatComponent for WhenComponent<M> {}

impl<M: SmallMonth + 'static> ValueOnFlat for WhenComponent<M> {
    fn mount_value(&self, value: ShownValue, ctx: FlatCtx) -> Box<dyn MountedFlatValue> {
        Box::new(MountedWhen::<M>::mount(self.setup.clone(), &value, &ctx))
    }
}

impl<M: SmallMonth + 'static> Primitive for WhenComponent<M> {}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use fs_components_form::capability::{Draft, DraftAt};
    use fs_components_form::form_write::NoWrite;
    use fs_components_form::state::{Allowed, Aspect, States};
    use fs_kernel_decision::Ruling;
    use fs_types::BasicType;
    use fs_types::value_kind::BasicKind;

    use super::kind::LeafKind;
    use super::typing::Typing;

    #[test]
    fn what_the_face_types_is_skipped_while_the_value_may_not_be_written() {
        let date = BasicKind::of(BasicType::Date).expect("a leaf for date");
        let typing = Typing {
            draft: Arc::new(Draft::new(Arc::new(LeafKind(date)), Arc::new(NoWrite))),
            states: Arc::new(States::new()),
        };
        let at = DraftAt::default();
        typing.takes("2026-12-10");
        assert!(typing.draft.kept(&at).is_none(), "nobody had a say");
        for aspect in [Aspect::Show, Aspect::Use, Aspect::Write] {
            let _told = typing.states.tell(aspect, Ruling::Yes(Allowed));
        }
        typing.takes("2026-12-10");
        assert!(typing.draft.kept(&at).is_some());
    }
}
