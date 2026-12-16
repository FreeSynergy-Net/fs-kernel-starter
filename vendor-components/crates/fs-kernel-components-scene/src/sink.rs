//! Pattern: Bridge (abstraction side) – the place in a Blinc interface where the engine's picture appears.

use fs_interfaces::object::Registry;
use fs_kernel_scene_frame::{
    BufferIndex, FrameError, FrameReady, FrameSink, FrameTransport, SwapSet, TransportOffer,
};

use crate::Board;
use crate::board::State;
use crate::import::{Import, Inlet, imports};

/// Pattern: Bridge (abstraction side) – takes the engine's pictures over and puts the shown one on the [`Board`] that
/// [`crate::SceneView`] draws.
pub struct BlincFrameSink {
    imports: Registry<dyn Import>,
    inlet: Option<Box<dyn Inlet>>,
    shown: Option<BufferIndex>,
    board: Board,
}

impl BlincFrameSink {
    /// A sink that puts its pictures on `board`.
    pub fn new(board: Board) -> Self {
        Self {
            imports: imports(),
            inlet: None,
            shown: None,
            board,
        }
    }
}

impl FrameSink for BlincFrameSink {
    fn imports(&self) -> Vec<TransportOffer> {
        self.imports
            .iter()
            .filter_map(FrameTransport::offer)
            .collect()
    }

    fn attach(&mut self, set: SwapSet) -> Result<(), FrameError> {
        let way = self
            .imports
            .get(&set.transport.0)
            .ok_or_else(|| FrameError::Unsupported {
                transport: set.transport.clone(),
                why: "this host does not import it".into(),
            })?;
        self.inlet = None;
        self.shown = None;
        self.inlet = Some(way.open(set)?);
        Ok(())
    }

    fn show(&mut self, ready: FrameReady) -> Result<Option<BufferIndex>, FrameError> {
        let inlet = self.inlet.as_ref().ok_or(FrameError::NotOpen)?;
        if usize::from(ready.buffer.0) >= inlet.buffers() {
            return Err(FrameError::UnknownBuffer(ready.buffer));
        }
        self.board.put_picture(inlet.read(ready.buffer)?);
        Ok(self.shown.replace(ready.buffer))
    }

    fn detach(&mut self) {
        self.inlet = None;
        self.shown = None;
        self.board.clear(State::Loading);
    }
}
