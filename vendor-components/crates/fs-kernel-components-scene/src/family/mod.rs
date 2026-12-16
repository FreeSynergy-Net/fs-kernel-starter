//! The scene (3D) family (CV-3c): the common base of `fs_components_form::component` extended with scene nodes, in the words
//! of scene-stage (glTF 2.0). No engine code, no look. No kind here extends a flat kind.
//!
//! Pattern: Facade – declares and re-exports; each file names its own pattern.

mod component;
mod grains;
mod placement;

pub use component::{MountedScene, MountedSceneValue, SceneComponent, SceneCtx};
pub use grains::{Figure, Group, SceneChild, Space, Thing};
pub use placement::Placement;
