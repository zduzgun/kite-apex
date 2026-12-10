// Experimental scorer shares the shipping docking command's crate and entry point.
fn affinity_score(args: &[std::ffi::OsString]) -> std::process::ExitCode {
    use std::process::{Command, ExitCode};
    let run = || -> std::io::Result<_> {
        let python = std::env::var_os("KITE_AFFINITY_PYTHON").unwrap_or_else(|| {
            if cfg!(windows) { "python".into() } else { "python3".into() }
        });
        Command::new(python)
            .args(["-B", "-c", include_str!("score_fixed.py")])
            .args(args)
            .env("KITE_AFFINITY_EXECUTABLE", std::env::current_exe()?)
            .status()
    };
    match run() {
        Ok(status) => ExitCode::from(status.code().and_then(|c| u8::try_from(c).ok()).unwrap_or(1)),
        Err(e) => {
            eprintln!("KITE Apex Affinity could not start its experimental model runtime: {e}. Set KITE_AFFINITY_PYTHON to the configured interpreter.");
            ExitCode::FAILURE
        }
    }
}
