use std::io;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

fn binary_directory() -> io::Result<PathBuf> {
    let executable = std::env::current_exe()?;
    let contents = executable
        .parent()
        .and_then(Path::parent)
        .ok_or_else(|| io::Error::other("missing application bundle directory"))?;

    match std::fs::read_to_string(contents.join("Resources/bin-dir")) {
        Ok(directory) => {
            let directory = PathBuf::from(directory);
            if !directory.is_absolute() {
                return Err(io::Error::other("invalid AgentBell installation directory"));
            }
            Ok(directory)
        }
        // When opened from an extracted archive, the binaries sit beside AgentBell.app.
        Err(error) if error.kind() == io::ErrorKind::NotFound => contents
            .parent()
            .and_then(Path::parent)
            .map(Path::to_path_buf)
            .ok_or_else(|| io::Error::other("missing AgentBell binaries")),
        Err(error) => Err(error),
    }
}

fn open_agentbell() -> io::Result<()> {
    let directory = binary_directory()?;
    let opened_settings = Command::new(directory.join("agentbell"))
        .arg("settings")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|status| status.success());

    if !opened_settings {
        Command::new(directory.join("agentbell-overlay"))
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()?;
    }
    Ok(())
}

fn main() -> std::process::ExitCode {
    match open_agentbell() {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("AgentBell could not start: {error}");
            std::process::ExitCode::FAILURE
        }
    }
}
