//! The capability every mounted component has.
//!
//! Pattern: Mixin over a State object, an Observer of the decision standard. Deviation: interaction states come from the
//! input, not from a ruling.

use fs_kernel_decision::Ruling;

use super::{Allowed, Aspect, Holding, Reason, StateName, States};
use crate::capability::Told;
use crate::component::Mounted;

/// Pattern: Mixin over a State object – the states of an element, the same in both families.
pub trait HasState: Mounted {
    /// The ONE accessor a component writes.
    fn states(&self) -> &States;

    /// Tell, don't ask: the decider's answer about one aspect.
    fn tell(&self, aspect: Aspect, ruling: Ruling<Allowed, Reason>) -> Told {
        self.states().tell(aspect, ruling)
    }

    /// Whether `state` holds, and why.
    fn holds(&self, state: &StateName) -> Holding {
        self.states().holds(state)
    }

    /// A container passes its states down; no container writes this itself.
    fn inherit(&self, parent: &dyn HasState) -> Told {
        self.states().inherit(parent.states())
    }
}
