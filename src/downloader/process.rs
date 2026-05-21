use std::io::{BufRead, BufReader};
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::thread;

pub fn run_yt_dlp(args: &[String], mut on_output_line: impl FnMut(String)) -> Result<(), String> {
    let mut command = Command::new("yt-dlp");
    command.args(args).stdout(Stdio::piped()).stderr(Stdio::piped());

    let mut child = command.spawn().map_err(|err| err.to_string())?;
    let stdout = child.stdout.take().ok_or("Failed to capture stdout")?;
    let stderr = child.stderr.take().ok_or("Failed to capture stderr")?;

    let (sender, receiver) = mpsc::channel::<StreamMsg>();
    let stdout_handle = spawn_reader(stdout, sender.clone(), false);
    let stderr_handle = spawn_reader(stderr, sender, true);

    let mut stderr_output = String::new();
    let mut done = 0;
    while done < 2 {
        match receiver.recv() {
            Ok(StreamMsg::Line { text, is_stderr }) => {
                if is_stderr {
                    stderr_output.push_str(&text);
                    stderr_output.push('\n');
                }
                on_output_line(text);
            }
            Ok(StreamMsg::Done) => done += 1,
            Err(err) => return Err(err.to_string()),
        }
    }

    let status = child.wait().map_err(|err| err.to_string())?;
    let _ = stdout_handle.join();
    let _ = stderr_handle.join();

    if status.success() {
        Ok(())
    } else if stderr_output.trim().is_empty() {
        Err(format!("yt-dlp exited with {status}"))
    } else {
        Err(stderr_output)
    }
}

enum StreamMsg {
    Line { text: String, is_stderr: bool },
    Done,
}

fn spawn_reader(
    reader: impl std::io::Read + Send + 'static,
    sender: mpsc::Sender<StreamMsg>,
    is_stderr: bool,
) -> thread::JoinHandle<()> {
    thread::spawn(move || {
        let buf = BufReader::new(reader);
        for line in buf.lines() {
            match line {
                Ok(text) => {
                    let _ = sender.send(StreamMsg::Line { text, is_stderr });
                }
                Err(_) => break,
            }
        }
        let _ = sender.send(StreamMsg::Done);
    })
}
