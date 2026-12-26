use std::env;
use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct Config {
    pub port: u16,
    pub upload_dir: PathBuf,
    pub max_upload_size: u64,
}

const DEFAULT_MAX_UPLOAD_SIZE: u64 = 20 * 1024 * 1024 * 1024; // 20 GB

impl Config {
    pub fn from_env() -> Self {
        let port = env::var("SERVER_PORT")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(3030);

        let upload_dir = env::var_os("UPLOAD_DIR")
            .map(PathBuf::from)
            .unwrap_or_else(default_upload_dir);

        let max_upload_size = env::var("MAX_UPLOAD_SIZE")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(DEFAULT_MAX_UPLOAD_SIZE);

        Config {
            port,
            upload_dir,
            max_upload_size,
        }
    }
}

/// Inside the project, the `uploads` folder shared by all servers.
/// For a standalone executable, an `uploads` folder beside it.
fn default_upload_dir() -> PathBuf {
    let exe_dir = env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(PathBuf::from))
        .unwrap_or_else(|| PathBuf::from("."));

    exe_dir
        .ancestors()
        .find(|dir| dir.join("nodejs-server").is_dir() && dir.join("rust-server").is_dir())
        .unwrap_or(&exe_dir)
        .join("uploads")
}
