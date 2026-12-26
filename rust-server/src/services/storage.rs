use std::io;
use std::path::{Path, PathBuf};
use tokio::fs;
use uuid::Uuid;

/// Ensures the upload directory exists
pub fn ensure_upload_dir(dir: &Path) -> io::Result<()> {
    std::fs::create_dir_all(dir)
}

/// Lists visible files in a directory
pub async fn list_files(dir: &Path) -> io::Result<Vec<String>> {
    let mut files = Vec::new();
    let mut entries = fs::read_dir(dir).await?;

    while let Some(entry) = entries.next_entry().await? {
        if entry.file_type().await?.is_file() {
            if let Some(name) = entry.file_name().to_str() {
                if !name.starts_with('.') {
                    files.push(name.to_string());
                }
            }
        }
    }

    // Sort files alphabetically
    files.sort();
    Ok(files)
}

/// A hidden file that holds an upload in progress and is deleted on drop
pub struct TempFile(PathBuf);

impl TempFile {
    pub fn new(dir: &Path) -> Self {
        TempFile(dir.join(format!(".upload-{}.part", Uuid::new_v4())))
    }

    pub fn path(&self) -> &Path {
        &self.0
    }

    /// Moves the finished upload to a free name, returning the name used
    pub async fn publish(self, dir: &Path, name: &str) -> io::Result<String> {
        let parts = Path::new(name);
        let stem = parts.file_stem().unwrap_or_default().to_string_lossy();
        let extension = parts
            .extension()
            .map_or(String::new(), |e| format!(".{}", e.to_string_lossy()));

        for count in 0.. {
            let candidate = match count {
                0 => name.to_string(),
                _ => format!("{} ({}){}", stem, count, extension),
            };
            let target = dir.join(&candidate);

            // create_new claims the name atomically, so uploads cannot overwrite each other
            match fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&target)
                .await
            {
                Ok(_) => {
                    fs::rename(&self.0, &target).await?;
                    return Ok(candidate);
                }
                Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(e) => return Err(e),
            }
        }
        unreachable!("ran out of candidate filenames")
    }
}

impl Drop for TempFile {
    fn drop(&mut self) {
        // Already renamed after a successful upload, so failure here is expected then
        let _ = std::fs::remove_file(&self.0);
    }
}
