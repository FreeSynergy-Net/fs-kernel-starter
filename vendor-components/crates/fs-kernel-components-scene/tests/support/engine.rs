//! Pattern: Test Double (Fake) – an engine without a GPU: it writes a given picture into real `cpu-shared` memfd blocks and
//! reports what the test tells it to.

use std::cell::RefCell;

use std::rc::Rc;
use std::time::Duration;

use fs_interfaces::module::Refusal;
use fs_interfaces::object::Node;
use fs_kernel_scene_frame::{
    BufferIndex, BufferTicket, FrameError, FrameReady, FrameSeq, FrameSource, FrameSpec,
    PixelFormat, RawOsHandle, Reach, SceneInput, SwapSet, Tick, TransportId, TransportOffer,
};
use fs_kernel_scene_stage::{Anchor, SceneChange, Signal, Stage};
use fs_scene_transport_shm::Block;

/// What the test reads and sets while the host owns the engine.
#[derive(Default)]
pub struct Script {
    pub log: Vec<String>,
    pub shown: Option<Node>,
    pub changes: Vec<SceneChange>,
    pub signals: Vec<Signal>,
    pub anchors: Vec<Anchor>,
    pub inputs: Vec<SceneInput>,
    pub lost: bool,
}

pub type Painter = Box<dyn Fn(u32, u32) -> [u8; 4]>;

pub struct FakeEngine {
    pub script: Rc<RefCell<Script>>,
    painter: Painter,
    format: PixelFormat,
    blocks: Vec<Block>,
    next: u8,
    spec: Option<FrameSpec>,
}

impl FakeEngine {
    pub fn new(format: PixelFormat, painter: Painter) -> Self {
        Self {
            script: Rc::default(),
            painter,
            format,
            blocks: Vec::new(),
            next: 0,
            spec: None,
        }
    }
}

impl FrameSource for FakeEngine {
    fn exports(&self) -> Vec<TransportOffer> {
        vec![TransportOffer::new("cpu-shared", Reach::SameMachine)]
    }

    fn open(&mut self, spec: &FrameSpec, _: &[TransportOffer]) -> Result<SwapSet, FrameError> {
        let (width, height) = (spec.size.width, spec.size.height);
        let stride = u64::from(width) * 4;
        let size = stride * u64::from(height);
        self.script
            .borrow_mut()
            .log
            .push(format!("open {width}x{height}"));
        self.blocks.clear();
        let mut buffers = Vec::new();
        for _ in 0..2 {
            let block = Block::new(usize::try_from(size).expect("fits")).expect("block");
            let mut ticket = BufferTicket::default()
                .with("stride", stride)
                .with("size", size);
            let handle = block.share().expect("share").release();
            ticket.handles.push(RawOsHandle(handle));
            self.blocks.push(block);
            buffers.push(ticket);
        }
        let spec = FrameSpec {
            format: self.format,
            ..*spec
        };
        self.spec = Some(spec);
        Ok(SwapSet {
            transport: TransportId::new("cpu-shared"),
            spec,
            buffers,
        })
    }

    fn frame(&mut self, tick: &Tick) -> Result<FrameReady, FrameError> {
        self.script
            .borrow_mut()
            .inputs
            .extend_from_slice(&tick.input);
        if self.script.borrow().lost {
            return Err(FrameError::Lost("scripted".into()));
        }
        let spec = self.spec.ok_or(FrameError::NotOpen)?;
        let buffer = self.next;
        self.next = 1 - buffer;
        let picture: Vec<u8> = (0..spec.size.height)
            .flat_map(|y| (0..spec.size.width).map(move |x| (x, y)))
            .flat_map(|(x, y)| (self.painter)(x, y))
            .collect();
        assert!(self.blocks[usize::from(buffer)].write(&picture));
        Ok(FrameReady {
            buffer: BufferIndex(buffer),
            seq: FrameSeq(1),
            scene_time: Duration::ZERO,
        })
    }

    fn release(&mut self, buffer: BufferIndex) {
        self.script
            .borrow_mut()
            .log
            .push(format!("release {}", buffer.0));
    }

    fn close(&mut self) {
        self.spec = None;
    }
}

impl Stage for FakeEngine {
    fn show(&mut self, scene: &Node) -> Result<(), Refusal> {
        self.script.borrow_mut().shown = Some(scene.clone());
        Ok(())
    }

    fn change(&mut self, changes: &[SceneChange]) -> Result<(), Refusal> {
        self.script.borrow_mut().changes.extend_from_slice(changes);
        Ok(())
    }

    fn signals(&mut self) -> Vec<Signal> {
        std::mem::take(&mut self.script.borrow_mut().signals)
    }

    fn anchors(&mut self) -> Vec<Anchor> {
        self.script.borrow().anchors.clone()
    }
}
