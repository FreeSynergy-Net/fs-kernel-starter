//! Pattern: Mediator – the one place where modules, engine, sink and form description meet; none of them knows another.
//!
//! No call waits for a module: the answers of `Dispatch` are polled once per step.

use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll, Waker};
use std::time::Duration;

use fs_interfaces::module::Applied;
use fs_interfaces::object::{Dispatch, Node, Renderer, Reply};
use fs_kernel_scene_frame::{
    FrameError, FrameSink, FrameSize, FrameSpec, PixelFormat, SceneInput, Tick, pick_transport,
};
use fs_kernel_scene_stage::{Scene3d, SceneChange};

use crate::board::{Label, State};
use crate::objects::Objects;
use crate::source::{Question, Source, source};
use crate::{BlincFrameSink, Board, Engine, SceneDescription};

/// A new size is taken over when it has not changed for this long; until then the last picture is scaled.
const SETTLE: Duration = Duration::from_millis(150);

fn poll<T>(reply: &mut Pin<Box<dyn Future<Output = T> + '_>>) -> Poll<T> {
    reply.as_mut().poll(&mut Context::from_waker(Waker::noop()))
}

/// Pattern: Mediator – runs one open `scene` block.
pub struct SceneHost<'d> {
    description: SceneDescription,
    dispatch: &'d dyn Dispatch,
    engine: Box<dyn Engine>,
    sink: BlincFrameSink,
    board: Board,
    objects: Objects,
    source: Box<dyn Source>,
    trees: Vec<Question<'d>>,
    commands: Vec<Reply<'d, Applied>>,
    size: FrameSize,
    scale_milli: u32,
    resized: Option<(FrameSize, Duration)>,
    problem: Option<String>,
    /// Why the last full read is not all there is; kept apart so that it never hides a refusal.
    cut: Option<String>,
}

impl<'d> SceneHost<'d> {
    /// Open the block at `size` physical pixels: its objects are asked for now, the picture comes with the following steps.
    pub fn open(
        description: SceneDescription,
        dispatch: &'d dyn Dispatch,
        engine: Box<dyn Engine>,
        size: FrameSize,
        scale_milli: u32,
    ) -> Self {
        let board = Board::default();
        let source = source(&description.kind, &description.subject);
        let mut host = Self {
            description,
            dispatch,
            engine,
            sink: BlincFrameSink::new(board.clone()),
            board,
            objects: Objects::default(),
            source,
            trees: Vec::new(),
            commands: Vec::new(),
            size,
            scale_milli,
            resized: None,
            problem: None,
            cut: None,
        };
        host.reopen();
        host
    }

    /// What the view reads.
    pub fn board(&self) -> Board {
        self.board.clone()
    }

    /// Why the block is unavailable or a change was refused, else why the picture is cut; for the log (never shown to
    /// the person).
    pub fn problem(&self) -> Option<&str> {
        self.problem.as_deref().or(self.cut.as_deref())
    }

    /// The display scale the block was opened with, in thousandths.
    pub fn scale_milli(&self) -> u32 {
        self.scale_milli
    }

    /// The block has another size now.
    pub fn resize(&mut self, size: FrameSize) {
        let wanted = (size != self.size).then_some((size, Duration::ZERO));
        if self.resized.map(|(s, _)| s) != wanted.map(|(s, _)| s) {
            self.resized = wanted;
        }
    }

    /// A record changed (our command or anyone's: the module's change notice). What shows it is asked again.
    pub fn changed(&mut self, record: &str) {
        let question = self
            .source
            .changed(self.dispatch, record, self.objects.get(record));
        self.trees.push(question);
    }

    /// One host frame.
    pub fn step(&mut self, delta: Duration, input: Vec<SceneInput>) {
        if self.board.take_retry() {
            self.reopen();
        }
        if self.board.state() == State::Unavailable {
            return;
        }
        self.take_answers();
        self.settle(delta);
        if self.board.state() == State::Unavailable || !self.scene_is_open() {
            return;
        }
        if let Err(error) = self.picture(delta, input) {
            self.give_up(error.to_string());
        }
    }

    fn scene_is_open(&self) -> bool {
        self.trees.iter().all(|question| question.parent.is_some())
    }

    fn reopen(&mut self) {
        self.engine.close();
        self.sink.detach();
        self.board.clear(State::Loading);
        self.problem = None;
        self.cut = None;
        self.commands.clear();
        self.trees = vec![self.source.all(self.dispatch)];
    }

    fn give_up(&mut self, why: String) {
        self.engine.close();
        self.sink.detach();
        self.board.clear(State::Unavailable);
        self.trees.clear();
        self.commands.clear();
        self.problem = Some(why);
    }

    #[allow(clippy::result_large_err)] // the closure inside returns the contract's `Refusal`
    fn take_answers(&mut self) {
        let mut applied = Vec::new();
        let mut refused = None;
        self.commands.retain_mut(|reply| match poll(reply) {
            Poll::Pending => true,
            Poll::Ready(Ok(done)) => {
                applied.push(done.record);
                false
            }
            Poll::Ready(Err(refusal)) => {
                refused = Some(format!("{refusal:?}"));
                false
            }
        });
        if refused.is_some() {
            self.problem = refused;
        }
        for record in applied {
            self.changed(&record);
        }
        // In the order asked: a later answer never overtakes an earlier one.
        while let Some(question) = self.trees.first_mut() {
            let Poll::Ready(answer) = poll(&mut question.reply) else {
                break;
            };
            let parent = self.trees.remove(0).parent;
            let done = answer
                .and_then(|answer| {
                    if parent.is_none() {
                        self.cut = answer.cut;
                    }
                    Scene3d.render(&answer.tree)
                })
                .map_err(|refusal| format!("{refusal:?}"))
                .and_then(|scene| match parent {
                    None => self.show_all(&scene),
                    Some(parent) => self.put(parent, scene),
                });
            if let Err(why) = done {
                self.give_up(why);
                break;
            }
        }
    }

    fn show_all(&mut self, scene: &Node) -> Result<(), String> {
        self.engine
            .show(scene)
            .map_err(|refusal| format!("{refusal:?}"))?;
        self.objects.clear();
        self.objects.learn(scene, "");
        if self.board.state() == State::Loading {
            self.open_stream().map_err(|e| e.to_string())?;
        }
        Ok(())
    }

    fn put(&mut self, parent: String, node: Node) -> Result<(), String> {
        self.objects.learn(&node, &parent);
        self.engine
            .change(&[SceneChange::Put { parent, node }])
            .map_err(|refusal| format!("{refusal:?}"))
    }

    fn open_stream(&mut self) -> Result<(), FrameError> {
        let chosen = pick_transport(&self.engine.exports(), &self.sink.imports())
            .ok_or(FrameError::NoCommonTransport)?;
        let spec = FrameSpec {
            size: self.size,
            format: PixelFormat::Rgba8UnormSrgb,
            scale_milli: self.scale_milli,
            alpha: false,
        };
        let set = self.engine.open(&spec, &[chosen])?;
        self.sink.attach(set)
    }

    fn settle(&mut self, delta: Duration) {
        let Some((size, stable)) = self.resized else {
            return;
        };
        let stable = stable + delta;
        if stable < SETTLE {
            self.resized = Some((size, stable));
            return;
        }
        self.resized = None;
        self.size = size;
        // While the first tree is still on its way, `show_all` opens at the new size.
        if self.board.state() == State::Running
            && let Err(error) = self.open_stream()
        {
            self.give_up(error.to_string());
        }
    }

    fn picture(&mut self, delta: Duration, input: Vec<SceneInput>) -> Result<(), FrameError> {
        let ready = self.engine.frame(&Tick { delta, input })?;
        if let Some(old) = self.sink.show(ready)? {
            self.engine.release(old);
        }
        let mut anchors = self.engine.anchors();
        anchors.sort_by(|a, b| b.distance.total_cmp(&a.distance));
        let labels = anchors
            .into_iter()
            .filter(|a| a.in_sight)
            .filter_map(|a| {
                let text = self.objects.get(&a.node)?.label.clone()?;
                Some(Label {
                    text,
                    x: a.x,
                    y: a.y,
                })
            })
            .collect();
        self.board.put_labels(labels);
        for signal in self.engine.signals() {
            for line in &self.description.on_signal {
                if let Some(command) = line.command_for(&signal) {
                    self.commands.push(self.dispatch.send(command));
                }
            }
        }
        Ok(())
    }
}
