//! `fs-starter`: the host as a process. Pattern: Facade; everything is in the library.

use std::process::ExitCode;

fn main() -> ExitCode {
    // SAFETY: the FIRST line of `main`, before this program or a library it uses has started a thread (the one promise
    // `enable_motion_promotion` asks for: it changes the environment, which is unsound while another thread reads or writes it).
    // Blinc `fs-blinc-3.2` has the motion promotion OFF by default; without it the page text is drawn over a dialog (the dialog
    // lies in a motion container, painted under the text). A value the person set (`BLINC_MOTION_PROMOTION=0|1`) is left alone.
    unsafe { fs_components_app::enable_motion_promotion() };
    let args: Vec<String> = std::env::args_os()
        .skip(1)
        .map(|w| w.to_string_lossy().into_owned())
        .collect();
    fs_starter_host::run(&args)
}
