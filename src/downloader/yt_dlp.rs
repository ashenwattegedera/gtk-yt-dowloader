use std::path::PathBuf;
use std::thread;

use std::sync::mpsc::Sender;

use super::process;
use super::progress;

#[derive(Clone, Copy, Debug)]
pub enum DownloadMode {
    Video,
    Audio,
}

#[derive(Clone, Debug)]
pub enum DownloadEvent {
    Progress { percent: Option<f64>, status: String },
    Completed { file_path: Option<PathBuf> },
    Failed(String),
}

pub fn start_download(url: String, mode: DownloadMode, output_dir: PathBuf, sender: Sender<DownloadEvent>) {
    // Run yt-dlp on a background thread so the GTK main loop stays responsive.
    thread::spawn(move || {
        let args = build_args(&url, mode, &output_dir);

        let mut final_path: Option<PathBuf> = None;
        let result = process::run_yt_dlp(&args, |line| {
            if let Some(path) = parse_output_path(&line) {
                final_path = Some(path);
                return;
            }

            let info = progress::parse_progress_line(&line);
            let status = match (&info.percent, &info.speed) {
                (Some(_), Some(speed)) => format!("{} ({speed})", info.status),
                _ => info.status.clone(),
            };
            let _ = sender.send(DownloadEvent::Progress {
                percent: info.percent,
                status,
            });
        });

        match result {
            Ok(()) => {
                let _ = sender.send(DownloadEvent::Completed {
                    file_path: final_path,
                });
            }
            Err(err) => {
                let _ = sender.send(DownloadEvent::Failed(err));
            }
        }
    });
}

fn build_args(url: &str, mode: DownloadMode, output_dir: &PathBuf) -> Vec<String> {
    let mut args = vec![
        "--newline".to_string(),
        "--progress".to_string(),
        "-P".to_string(),
        output_dir.to_string_lossy().to_string(),
    ];

    if matches!(mode, DownloadMode::Audio) {
        args.push("-x".to_string());
        args.push("--audio-format".to_string());
        args.push("mp3".to_string());
    }

    args.push(url.to_string());
    args
}

fn parse_output_path(line: &str) -> Option<PathBuf> {
    if let Some(path) = line.split_once("Destination: ").map(|(_, rest)| rest) {
        return Some(PathBuf::from(path.trim()));
    }

    if let Some((_, rest)) = line.split_once("Merging formats into ") {
        let trimmed = rest.trim().trim_matches('"');
        if !trimmed.is_empty() {
            return Some(PathBuf::from(trimmed));
        }
    }

    if let Some((before, _)) = line.split_once(" has already been downloaded") {
        let trimmed = before.trim();
        if let Some(path) = trimmed.split_whitespace().next() {
            if !path.is_empty() {
                return Some(PathBuf::from(path.trim_matches('"')));
            }
        }
    }

    None
}
