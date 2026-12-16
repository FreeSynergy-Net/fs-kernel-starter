//! What wgpu reports that nobody asked for, printed as one stable line.
//!
//! Pattern: Observer - the device calls the handler for every error that no error scope took; the handler only reports.
//!
//! Without a handler wgpu panics on the LATER, harmless-looking error (e.g. "texture view is invalid") and hides the first one
//! (the failed `create_texture`, with its size and format). The line starts with [`PREFIX`] so a tester's output file can be searched.

/// The start of every line this module prints; stable, searched for in logs.
pub const PREFIX: &str = "wgpu-uncaptured-error:";

/// The start of the line a lost device prints; stable, searched for in logs.
pub const LOST_PREFIX: &str = "wgpu-device-lost:";

/// The one line for a lost device: [`LOST_PREFIX`], the reason, the message of the driver (line breaks as ` | `).
pub fn device_lost_line(reason: wgpu::DeviceLostReason, message: &str) -> String {
    let flat: Vec<&str> = message
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect();
    format!("{LOST_PREFIX} reason={reason:?} {}", flat.join(" | "))
}

/// The one line for an error: [`PREFIX`], a space, the text of the error with line breaks turned into ` | `.
pub fn uncaptured_error_line(error: &wgpu::Error) -> String {
    let text = error.to_string();
    let flat: Vec<&str> = text
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect();
    format!("{PREFIX} {}", flat.join(" | "))
}

/// The start of every log line this module prints; stable, searched for in logs.
pub const LOG_PREFIX: &str = "wgpu-log:";

/// Whether a log record of `level` from `target` is wanted: warnings and errors of wgpu, naga and blinc (the driver's reason for a
/// lost device is logged there), and the information lines of blinc (the adapter it chose). With `verbose` every level of those
/// three families (`FS_GPU_LOG=trace`: to find which step lost the device).
pub fn log_wanted(target: &str, level: log::Level, verbose: bool) -> bool {
    let ours = ["wgpu", "naga", "blinc"]
        .iter()
        .any(|p| target.starts_with(p));
    ours && (verbose
        || level <= log::Level::Warn
        || (level == log::Level::Info && target.starts_with("blinc")))
}

/// The environment variable that asks for every level: `FS_GPU_LOG=debug` or `trace`.
pub const LOG_ENV: &str = "FS_GPU_LOG";

/// The level `FS_GPU_LOG` asks for, if it says one of `debug` and `trace` (any case).
pub fn verbose_level(value: Option<&str>) -> Option<log::LevelFilter> {
    match value.map(|v| v.trim().to_ascii_lowercase()).as_deref() {
        Some("debug") => Some(log::LevelFilter::Debug),
        Some("trace") => Some(log::LevelFilter::Trace),
        _ => None,
    }
}

/// Prints a step of the picture path as `wgpu-stage: <name>`, so the line before a lost device says where it was.
pub fn stage(name: &str) {
    eprintln!("wgpu-stage: {name}");
}

/// The one line for a log record: [`LOG_PREFIX`], level, target, message (line breaks as ` | `).
pub fn log_line(level: log::Level, target: &str, message: &str) -> String {
    let flat: Vec<&str> = message
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect();
    format!("{LOG_PREFIX} {level} {target}: {}", flat.join(" | "))
}

struct StderrLog {
    verbose: bool,
}

impl log::Log for StderrLog {
    fn enabled(&self, metadata: &log::Metadata) -> bool {
        log_wanted(metadata.target(), metadata.level(), self.verbose)
    }

    fn log(&self, record: &log::Record) {
        if self.enabled(record.metadata()) {
            eprintln!(
                "{}",
                log_line(record.level(), record.target(), &record.args().to_string())
            );
        }
    }

    fn flush(&self) {}
}

/// Prints the warnings and errors of wgpu, naga and blinc to stderr as `wgpu-log: <level> <target>: <text>` (and blinc's information
/// lines), unless the process already has a logger, which then keeps its job.
pub fn report_gpu_log() {
    let asked = verbose_level(std::env::var(LOG_ENV).ok().as_deref());
    let logger = Box::leak(Box::new(StderrLog {
        verbose: asked.is_some(),
    }));
    if log::set_logger(logger).is_ok() {
        log::set_max_level(asked.unwrap_or(log::LevelFilter::Info));
    }
}

/// Makes `device` print every uncaptured error to stderr as `wgpu-uncaptured-error: <text>`, and a lost device as
/// `wgpu-device-lost: reason=<..> <text>` (a lost device makes every later texture and buffer "invalid" or "destroyed").
/// Both are only reported; what the caller sees (a panic of a later call, a failed frame) stays as it is.
pub fn report_uncaptured_errors(device: &wgpu::Device) {
    device.on_uncaptured_error(Box::new(|error: wgpu::Error| {
        eprintln!("{}", uncaptured_error_line(&error));
    }));
    device.set_device_lost_callback(|reason, message| {
        eprintln!("{}", device_lost_line(reason, &message));
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_lost_line_is_one_line_with_reason() {
        let line = device_lost_line(wgpu::DeviceLostReason::Unknown, "a\n b");
        assert_eq!(line, "wgpu-device-lost: reason=Unknown a | b");
    }

    #[test]
    fn only_the_gpu_crates_are_wanted() {
        assert!(log_wanted("wgpu_hal::dx12", log::Level::Error, false));
        assert!(log_wanted("blinc_gpu::renderer", log::Level::Info, false));
        assert!(!log_wanted("wgpu_core", log::Level::Info, false));
        assert!(log_wanted("wgpu_core", log::Level::Trace, true));
        assert!(!log_wanted("hyper", log::Level::Error, true));
        assert_eq!(
            verbose_level(Some(" Trace ")),
            Some(log::LevelFilter::Trace)
        );
        assert_eq!(verbose_level(Some("info")), None);
        assert_eq!(
            log_line(log::Level::Warn, "wgpu_hal", "a\n b"),
            "wgpu-log: WARN wgpu_hal: a | b"
        );
    }

    #[test]
    fn the_line_is_one_line_with_the_prefix() {
        let error = wgpu::Error::Validation {
            source: Box::new(std::io::Error::other("Texture 'layer_texture'\n  size 0")),
            description: "Texture 'layer_texture'\n  size 0".to_owned(),
        };
        let line = uncaptured_error_line(&error);
        assert!(line.starts_with(PREFIX), "{line}");
        assert!(!line.contains('\n'), "{line}");
        assert!(line.contains("layer_texture"), "{line}");
    }
}
