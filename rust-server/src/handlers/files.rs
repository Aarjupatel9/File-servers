use crate::config;
use crate::error::AppError;
use crate::services::storage::{self, TempFile};
use crate::templates;
use crate::utils::sanitize;

use actix_files::NamedFile;
use actix_multipart::Multipart;
use actix_web::{get, post, web, Error, HttpResponse, Result};
use futures::{StreamExt, TryStreamExt};
use log::info;
use tokio::io::AsyncWriteExt;

#[post("/upload")]
pub async fn upload(
    config: web::Data<config::Config>,
    mut payload: Multipart,
) -> Result<HttpResponse, Error> {
    let mut saved = 0;

    while let Some(mut field) = payload.try_next().await? {
        let Some(original) = field.content_disposition().get_filename() else {
            continue;
        };
        let name = sanitize::sanitize_filename(original)
            .ok_or_else(|| AppError::UploadError("Invalid filename".into()))?;

        // Removed automatically unless the upload completes
        let temp = TempFile::new(&config.upload_dir);
        let mut file = tokio::fs::File::create(temp.path())
            .await
            .map_err(AppError::IoError)?;
        let mut size: u64 = 0;

        while let Some(chunk) = field.next().await {
            let data = chunk
                .map_err(|e| AppError::UploadError(format!("Failed to read chunk: {}", e)))?;
            size += data.len() as u64;
            if size > config.max_upload_size {
                return Err(AppError::TooLarge.into());
            }
            file.write_all(&data).await.map_err(AppError::IoError)?;
        }
        file.flush().await.map_err(AppError::IoError)?;
        drop(file);

        let stored = temp
            .publish(&config.upload_dir, &name)
            .await
            .map_err(AppError::IoError)?;
        info!("Uploaded {} ({} bytes)", stored, size);
        saved += 1;
    }

    if saved == 0 {
        return Err(AppError::UploadError("No file uploaded".into()).into());
    }

    Ok(HttpResponse::SeeOther()
        .insert_header(("Location", "/files"))
        .finish())
}

// List available files
#[get("/files")]
pub async fn list_files(config: web::Data<config::Config>) -> Result<HttpResponse, Error> {
    let files = storage::list_files(&config.upload_dir)
        .await
        .map_err(AppError::IoError)?;

    Ok(HttpResponse::Ok()
        .content_type("text/html; charset=utf-8")
        .body(templates::files::render(files)))
}

// Handle file downloads
#[get("/download/{filename}")]
async fn download(
    config: web::Data<config::Config>,
    filename: web::Path<String>,
) -> Result<NamedFile> {
    // Only plain, visible filenames inside the upload folder are served
    if filename.starts_with('.') || filename.contains(['/', '\\']) {
        return Err(AppError::NotFound.into());
    }
    let path = config.upload_dir.join(filename.as_str());

    let is_file = tokio::fs::metadata(&path)
        .await
        .map(|m| m.is_file())
        .unwrap_or(false);
    if !is_file {
        return Err(AppError::NotFound.into());
    }

    Ok(NamedFile::open_async(path).await?)
}
