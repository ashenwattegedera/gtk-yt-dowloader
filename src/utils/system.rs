use std::env;

#[derive(Clone, Debug)]
pub struct Dependencies {
    pub yt_dlp: bool,
    pub ffmpeg: bool,
}

impl Dependencies {
    pub fn missing_names(&self) -> Vec<&'static str> {
        let mut missing = Vec::new();
        if !self.yt_dlp {
            missing.push("yt-dlp");
        }
        if !self.ffmpeg {
            missing.push("ffmpeg");
        }
        missing
    }

    pub fn is_ready(&self) -> bool {
        self.yt_dlp && self.ffmpeg
    }
}

pub fn check_dependencies() -> Dependencies {
    Dependencies {
        yt_dlp: binary_exists("yt-dlp"),
        ffmpeg: binary_exists("ffmpeg"),
    }
}

fn binary_exists(name: &str) -> bool {
    let Some(paths) = env::var_os("PATH") else {
        return false;
    };

    for path in env::split_paths(&paths) {
        let candidate = path.join(name);
        if candidate.is_file() {
            return true;
        }
    }

    false
}
