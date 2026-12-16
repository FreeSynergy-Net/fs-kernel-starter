//! What wgpu reports that nobody asked for, printed as one stable line.
//!
//! Pattern: Observer - the device calls the handler for every error that no error scope took; the handler only reports.
//!
//! Without a handler wgpu panics on the LATER, harmless-looking error (e.g. "texture view is invalid") and hides the first one
//! (the failed `create_texture`, with its size and format). The line starts with [`PREFIX`] so a tester's output file can be searched.

/// The start of every line this module prints; stable, searched for in logs.
pub const PREFIX: &str = "wgpu-uncaptured-error:";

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

/// Makes `device` print every uncaptured error to stderr as `wgpu-uncaptured-error: <text>`.
/// The error is only reported; what the caller sees (a panic of a later call, a failed frame) stays as it is.
pub fn report_uncaptured_errors(device: &wgpu::Device) {
    device.on_uncaptured_error(Box::new(|error: wgpu::Error| {
        eprintln!("{}", uncaptured_error_line(&error));
    }));
}

#[cfg(test)]
mod tests {
    use super::*;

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
