//! Pattern: Strategy – transport `cpu-shared`, importing half: the picture is read from shared memory.
//!
//! The ticket, the checks and the read-only mapping are those of the shared crate of the transport (`fs-scene-transport-shm`).
//! Colour: the bytes are sRGB-encoded and are passed on as they are; nothing is decoded or encoded here.

use std::collections::HashSet;

use fs_interfaces::object::Keyed;
use fs_kernel_scene_frame::{
    BufferIndex, BufferTicket, FrameError, FrameSpec, FrameTransport, PixelFormat, Reach, SwapSet,
    TransportId, TransportOffer,
};
use fs_scene_transport_shm::{CPU_SHARED, FIELD_SIZE, FIELD_STRIDE, Handle, Rows, SUPPORTED, View};

use super::{Import, Inlet};
use crate::Picture;

pub(crate) struct CpuShared;

impl Keyed for CpuShared {
    fn key(&self) -> &str {
        CPU_SHARED
    }
}

impl FrameTransport for CpuShared {
    fn offer(&self) -> Option<TransportOffer> {
        SUPPORTED.then(|| TransportOffer::new(CPU_SHARED, Reach::SameMachine))
    }
}

fn refuse(why: impl Into<String>) -> FrameError {
    FrameError::Unsupported {
        transport: TransportId::new(CPU_SHARED),
        why: why.into(),
    }
}

/// Where red, green, blue and alpha sit in a pixel of the other side. The one place that reads the pixel format.
fn order(format: PixelFormat) -> Result<[usize; 4], FrameError> {
    match format {
        PixelFormat::Rgba8UnormSrgb => Ok([0, 1, 2, 3]),
        PixelFormat::Bgra8UnormSrgb => Ok([2, 1, 0, 3]),
        PixelFormat::Rgba16Float => Err(refuse("this host shows 8 bit pictures only")),
    }
}

fn rows(spec: &FrameSpec, ticket: &BufferTicket) -> Result<Rows, FrameError> {
    let field = |name| {
        ticket
            .field(name)
            .ok_or_else(|| refuse(format!("the ticket has no `{name}`")))
    };
    let (stride, size) = (field(FIELD_STRIDE)?, field(FIELD_SIZE)?);
    let (width, height) = (spec.size.width, spec.size.height);
    Rows::checked(width, height, stride, size).ok_or_else(|| {
        refuse(format!(
            "{width}x{height}, stride {stride}, size {size} do not fit"
        ))
    })
}

/// One number in two places would give one handle two owners, and the second close could hit a handle that was reused in
/// the meantime. Such a set is refused untouched: nothing of it is taken over, so nothing of it is closed.
fn distinct(set: &SwapSet) -> Result<(), FrameError> {
    let mut seen = HashSet::new();
    let mut numbers = set.buffers.iter().flat_map(|ticket| &ticket.handles);
    if numbers.all(|handle| seen.insert(handle.0)) {
        Ok(())
    } else {
        Err(refuse("a handle number is named twice"))
    }
}

impl Import for CpuShared {
    fn open(&self, set: SwapSet) -> Result<Box<dyn Inlet>, FrameError> {
        distinct(&set)?;
        // Own every handle first: from here on each error closes them all.
        let owned: Vec<Vec<Option<Handle>>> = set
            .buffers
            .iter()
            .map(|ticket| {
                ticket
                    .handles
                    .iter()
                    // SAFETY: the contract moves the handles of a ticket to its receiver, and the set is consumed here, once.
                    .map(|h| unsafe { Handle::adopt(h.0) })
                    .collect()
            })
            .collect();
        let order = order(set.spec.format)?;
        let mut views = Vec::new();
        for (ticket, mut handles) in set.buffers.iter().zip(owned) {
            let rows = rows(&set.spec, ticket)?;
            let (Some(Some(handle)), true) = (handles.pop(), handles.is_empty()) else {
                return Err(refuse("a ticket carries exactly one handle"));
            };
            let view =
                View::open(handle, rows.size).map_err(|e| refuse(format!("cannot map: {e}")))?;
            views.push((view, rows));
        }
        Ok(Box::new(Views {
            mapped: views,
            order,
            spec: set.spec,
        }))
    }
}

struct Views {
    mapped: Vec<(View, Rows)>,
    order: [usize; 4],
    spec: FrameSpec,
}

impl Inlet for Views {
    fn buffers(&self) -> usize {
        self.mapped.len()
    }

    fn read(&self, buffer: BufferIndex) -> Result<Picture, FrameError> {
        let (view, rows) = self
            .mapped
            .get(usize::from(buffer.0))
            .ok_or(FrameError::UnknownBuffer(buffer))?;
        // The engine's numbers passed `Rows::checked`: 0 < row <= stride and stride * height == size <= `MAX_BLOCK`, so
        // neither product below overflows and the copy is never larger than that limit.
        let mut rgba = vec![0; rows.row * rows.height];
        for (y, line) in rgba.chunks_mut(rows.row).enumerate() {
            // The engine may write at any time: the bytes are copied out, never borrowed.
            if !view.copy_to(y * rows.stride, line) {
                return Err(refuse(format!("row {y} lies outside the block")));
            }
        }
        if self.order != [0, 1, 2, 3] {
            for pixel in rgba.as_chunks_mut::<4>().0 {
                let from = *pixel;
                for (to, at) in pixel.iter_mut().zip(self.order) {
                    *to = from[at];
                }
            }
        }
        // An opaque stream stays opaque whatever the engine left in the fourth byte.
        if !self.spec.alpha {
            rgba.as_chunks_mut::<4>()
                .0
                .iter_mut()
                .for_each(|pixel| pixel[3] = 255);
        }
        Ok(Picture {
            width: self.spec.size.width,
            height: self.spec.size.height,
            rgba,
        })
    }
}
