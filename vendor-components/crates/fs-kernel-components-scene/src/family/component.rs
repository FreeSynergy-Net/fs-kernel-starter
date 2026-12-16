//! A scene component and its mounted handle.
//!
//! Pattern: Composite (root of the 3D family) – told a value, it answers with scene nodes.

use std::sync::Arc;

use fs_components_form::component::{ChooseComponent, Component, MountedValue};
use fs_components_form::form_view::DrawCtx;
use fs_components_form::state::HasState;
use fs_interfaces::object::Command;
use fs_kernel_scene_stage::{OnSignal, SceneChange, Signal};

use super::{Placement, Thing};

/// Pattern: Parameter Object with Dependency Injection – what a scene component gets besides its value.
#[derive(Clone)]
pub struct SceneCtx {
    /// Words, language and clock (labels are drawn by the host).
    pub draw: DrawCtx,
    /// Who draws the values inside (the catalog).
    pub components: Arc<dyn ChooseComponent<dyn Thing>>,
    /// Where it stands.
    pub place: Placement,
    /// Which signal becomes which command (data of the description).
    pub on_signal: Arc<[OnSignal]>,
}

/// Pattern: Composite (root of the 3D family) – anything of the catalog that puts nodes on the stage; how it is mounted is
/// said by its grain.
pub trait SceneComponent: Component {}

/// Pattern: Composite (instance) – the handle of the 3D family; every one has states (`hidden` = not put, `disabled` = a
/// pick gives no command).
pub trait MountedScene: HasState {
    /// What to put on or take from the stage.
    fn nodes(&self) -> Vec<SceneChange>;

    /// A signal of the stage becomes a command of the served value.
    fn signal(&self, signal: &Signal) -> Option<Command>;
}

/// Pattern: Composite (instance) – a scene handle that shows one value; implemented by itself for whatever is both.
pub trait MountedSceneValue: MountedScene + MountedValue {}

impl<T: MountedScene + MountedValue + ?Sized> MountedSceneValue for T {}
