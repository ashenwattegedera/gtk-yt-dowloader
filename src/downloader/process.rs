use std::io::{BufRead, BufReader, Read};
use std::process::{Command, Stdio};
use std::thread;

pub fn run_yt_dlp(
    args: &[String],
    mut on_stdout_line: impl FnMut(String),
) -> Result<(), String> {
    let mut command = Command::new("yt-dlp");
    command.args(args).stdout(Stdio::piped()).stderr(Stdio::piped());

    let mut child = command.spawn().map_err(|err| err.to_string())?;
    let stdout = child.stdout.take().ok_or("Failed to capture stdout")?;
    let stderr = child.stderr.take().ok_or("Failed to capture stderr")?;

    let stderr_handle = thread::spawn(move || {
        let mut buffer = String::new();
        let _ = BufReader::new(stderr).read_to_string(&mut buffer);
        buffer
    });

    let reader = BufReader::new(stdout);
    for line in reader.lines() {
        match line {
            Ok(text) => on_stdout_line(text),
            Err(err) => return Err(err.to_string()),
        }
    }

    let status = child.wait().map_err(|err| err.to_string())?;
    let stderr_output = stderr_handle.join().unwrap_or_default();

    if status.success() {
        Ok(())
    } else if stderr_output.trim().is_empty() {
        Err(format!("yt-dlp exited with {status}"))
    } else {
        Err(stderr_output)
    }
}
