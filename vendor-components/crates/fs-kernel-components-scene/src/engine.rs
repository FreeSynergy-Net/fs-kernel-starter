//! Pattern: Bridge (implementation side) – the one engine object the host holds: it draws pictures and it holds the scene.

use fs_kernel_scene_frame::FrameSource;
use fs_kernel_scene_stage::Stage;

/// Pattern: Bridge (implementation side) – frame source and stage in ONE object; the host cannot tell whether it is the engine
/// itself or a proxy to an engine in another process.
pub trait Engine: FrameSource + Stage {}

impl<T: FrameSource + Stage + ?Sized> Engine for T {}
