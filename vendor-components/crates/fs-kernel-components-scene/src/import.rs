//! Pattern: Strategy (in a Registry) – the importing halves of the transports; a new way is a new object and one line here.

mod cpu_shared;

use fs_interfaces::object::Registry;
use fs_kernel_scene_frame::{BufferIndex, FrameError, FrameTransport, SwapSet};

use crate::Picture;

/// Pattern: Strategy (in a Registry) – the importing half of one transport: takes the buffers of a stream over.
pub(crate) trait Import: FrameTransport {
    /// Take over every ticket (and with it every handle: they are closed when the result is dropped, or on an error).
    fn open(&self, set: SwapSet) -> Result<Box<dyn Inlet>, FrameError>;
}

/// Pattern: Strategy – the open buffers of one transport.
pub(crate) trait Inlet: Send {
    /// How many buffers there are.
    fn buffers(&self) -> usize;

    /// The picture in `buffer`; only to be asked while the buffer belongs to the host.
    fn read(&self, buffer: BufferIndex) -> Result<Picture, FrameError>;
}

/// Every transport this host knows, best first.
pub(crate) fn imports() -> Registry<dyn Import> {
    let mut all: Registry<dyn Import> = Registry::new();
    all.register(Box::new(cpu_shared::CpuShared))
        .expect("transport keys are distinct");
    all
}
