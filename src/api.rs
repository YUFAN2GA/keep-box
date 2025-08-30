use crate::auth::{extract_tokens, handle_unauthorized_error, unauthorized_error};
use crate::config::{Config, TokenType};
use crate::file::Directory;
use crate::frontend_config::FrontendConfig;
use crate::header::{self, ContentDisposition};
use crate::paste::{Paste, PasteType};
use crate::util::{self, safe_path_join};
use actix_files::{Files, NamedFile};
use actix_multipart::Multipart;
use actix_web::http::StatusCode;
use actix_web::middleware::ErrorHandlers;
use actix_web::{delete, error, get, post, web, Error, HttpRequest, HttpResponse, Result};
use actix_web_grants::GrantsMiddleware;
use awc::Client;
use futures_util::stream::StreamExt;
use serde::{Deserialize, Serialize};
use std::convert::TryFrom;
use std::env;
use std::fs;
use std::path::PathBuf;
use std::sync::RwLock;
use std::time::{Duration, UNIX_EPOCH};
use uts2ts;


/// API response for upload operations
#[derive(Serialize, Deserialize)]
pub struct UploadResponse {
    /// Whether the operation was successful
    pub success: bool,
    /// Response message
    pub message: String,
    /// List of uploaded files
    pub files: Vec<FileResponse>,
}

/// File response in API
#[derive(Serialize, Deserialize)]
pub struct FileResponse {
    /// Name of the uploaded file
    pub filename: String,
    /// URL to access the file
    pub url: String,
    /// Size of the file in bytes
    pub size: usize,
}

/// File item for listing
#[derive(Serialize, Deserialize)]
pub struct FileItem {
    /// File name
    pub file_name: PathBuf,
    /// Original file name (before any modifications)
    pub original_name: Option<String>,
    /// File size in bytes
    pub file_size: u64,
    /// ISO8601 formatted creation date
    pub creation_date_utc: Option<String>,
    /// ISO8601 formatted expiration date
    pub expires_at_utc: Option<String>,
    /// Type of the file
    pub file_type: String,
    /// URL to access the file
    pub url: String,
}

/// Delete response
#[derive(Serialize, Deserialize)]
pub struct DeleteResponse {
    /// Whether the operation was successful
    pub success: bool,
    /// Response message
    pub message: String,
}

/// Error response
#[derive(Serialize, Deserialize)]
pub struct ErrorResponse {
    /// Whether the operation was successful (always false)
    pub success: bool,
    /// Error description
    pub error: String,
}

/// Version response
#[derive(Serialize, Deserialize)]
pub struct VersionResponse {
    /// Whether the operation was successful
    pub success: bool,
    /// Version string
    pub version: String,
}

/// JSON API upload endpoint - reuses upload logic from server.rs
#[post("/upload")]
#[actix_web_grants::protect("TokenType::Auth", ty = TokenType, error = unauthorized_error)]
async fn api_upload(
    request: HttpRequest,
    mut payload: Multipart,
    client: web::Data<Client>,
    config: web::Data<RwLock<Config>>,
) -> Result<HttpResponse, Error> {
    // Reuse the upload logic from server.rs
    let connection = request.connection_info().clone();
    let _host = connection.realip_remote_addr().unwrap_or("unknown host");
    let server_url = match config
        .read()
        .map_err(|_| error::ErrorInternalServerError("cannot acquire config"))?
        .server
        .url
        .clone()
    {
        Some(v) => v,
        None => {
            format!("{}://{}", connection.scheme(), connection.host(),)
        }
    };
    let time = util::get_system_time()?;
    let mut expiry_date = header::parse_expiry_date(request.headers(), time)?;
    if expiry_date.is_none() {
        expiry_date = config
            .read()
            .map_err(|_| error::ErrorInternalServerError("cannot acquire config"))?
            .paste
            .default_expiry
            .and_then(|v| time.checked_add(v).map(|t| t.as_millis()));
    }
    
    let mut files: Vec<FileResponse> = Vec::new();
    let mut success = true;
    let mut message = String::new();
    
    while let Some(item) = payload.next().await {
        let header_filename = header::parse_header_filename(request.headers())?;
        let mut field = item?;
        let content = ContentDisposition::from(
            field
                .content_disposition()
                .ok_or_else(|| {
                    error::ErrorInternalServerError("payload must contain content disposition")
                })?
                .clone(),
        );
        if let Ok(paste_type) = PasteType::try_from(&content) {
            let mut bytes = Vec::<u8>::new();
            while let Some(chunk) = field.next().await {
                bytes.append(&mut chunk?.to_vec());
            }
            if bytes.is_empty() {
                return Ok(HttpResponse::BadRequest().json(ErrorResponse {
                    success: false,
                    error: "invalid file size".to_string(),
                }));
            }
            
            // Check for duplicates (same logic as server.rs)
            if paste_type != PasteType::Oneshot
                && paste_type != PasteType::RemoteFile
                && paste_type != PasteType::OneshotUrl
                && expiry_date.is_none()
                && !config
                    .read()
                    .map_err(|_| error::ErrorInternalServerError("cannot acquire config"))?
                    .paste
                    .duplicate_files
                    .unwrap_or(true)
            {
                let bytes_checksum = util::sha256_digest(&*bytes)?;
                let config_read = config
                    .read()
                    .map_err(|_| error::ErrorInternalServerError("cannot acquire config"))?;
                if let Some(file) = Directory::try_from(config_read.server.upload_path.as_path())?
                    .get_file(bytes_checksum)
                {
                    files.push(FileResponse {
                        filename: file.path
                            .file_name()
                            .map(|v| v.to_string_lossy().to_string())
                            .unwrap_or_default(),
                        url: format!(
                            "{}/{}",
                            server_url,
                            file.path
                                .file_name()
                                .map(|v| v.to_string_lossy())
                                .unwrap_or_default()
                        ),
                        size: bytes.len(),
                    });
                    continue;
                }
            }
            
            let mut paste = Paste {
                data: bytes.to_vec(),
                type_: paste_type,
            };
            let mut file_name = match paste.type_ {
                PasteType::File | PasteType::Oneshot => {
                    let config_read = config
                        .read()
                        .map_err(|_| error::ErrorInternalServerError("cannot acquire config"))?;
                    paste.store_file(
                        content.get_file_name()?,
                        expiry_date,
                        header_filename,
                        &config_read,
                    )?
                }
                PasteType::RemoteFile => {
                    paste
                        .store_remote_file(expiry_date, &client, &config)
                        .await?
                }
                PasteType::Url | PasteType::OneshotUrl => {
                    let config_read = config
                        .read()
                        .map_err(|_| error::ErrorInternalServerError("cannot acquire config"))?;
                    paste.store_url(expiry_date, header_filename, &config_read)?
                }
            };
            
            let config_read = config
                .read()
                .map_err(|_| error::ErrorInternalServerError("cannot acquire config"))?;
            if let Some(handle_spaces_config) = config_read.server.handle_spaces {
                file_name = handle_spaces_config.process_filename(&file_name);
            }
            
            files.push(FileResponse {
                filename: file_name.clone(),
                url: format!("{server_url}/{file_name}"),
                size: paste.data.len(),
            });
        } else {
            success = false;
            message = "invalid form field".to_string();
            break;
        }
    }
    
    if success {
        message = "files uploaded successfully".to_string();
    }
    
    Ok(HttpResponse::Ok().json(UploadResponse {
        success,
        message,
        files,
    }))
}

/// JSON API list endpoint - reuses list logic from server.rs
#[get("/files")]
#[actix_web_grants::protect("TokenType::Auth", ty = TokenType, error = unauthorized_error)]
async fn api_list(config: web::Data<RwLock<Config>>) -> Result<HttpResponse, Error> {
    let config = config
        .read()
        .map_err(|_| error::ErrorInternalServerError("cannot acquire config"))?
        .clone();
    
    // Reuse the same logic as server.rs list endpoint
    let entries: Vec<FileItem> = fs::read_dir(config.server.upload_path)?
        .filter_map(|entry| {
            entry.ok().and_then(|e| {
                let metadata = match e.metadata() {
                    Ok(metadata) => {
                        if metadata.is_dir() {
                            return None;
                        }
                        metadata
                    }
                    Err(e) => {
                        error!("failed to read metadata: {e}");
                        return None;
                    }
                };
                let mut file_name = PathBuf::from(e.file_name());

                let creation_date_utc = metadata.created().ok().map(|v| {
                    let millis = v
                        .duration_since(UNIX_EPOCH)
                        .expect("Time since UNIX epoch should be valid.")
                        .as_millis();
                    uts2ts::uts2ts(
                        i64::try_from(millis).expect("UNIX time should be smaller than i64::MAX")
                            / 1000,
                    )
                    .as_string()
                });

                let expires_at_utc = if let Some(expiration) = file_name
                    .extension()
                    .and_then(|ext| ext.to_str())
                    .and_then(|v| v.parse::<i64>().ok())
                {
                    file_name.set_extension("");
                    if util::get_system_time().ok()?
                        > Duration::from_millis(expiration.try_into().ok()?)
                    {
                        return None;
                    }
                    Some(uts2ts::uts2ts(expiration / 1000).as_string())
                } else {
                    None
                };
                
                let file_type = determine_file_type(&file_name.to_string_lossy());
                
                // Try to read original filename from metadata file
                let original_name = {
                    let file_path = e.path();
                    let metadata_path = file_path.with_extension(format!("{}.metadata", 
                        file_path.extension().and_then(|s| s.to_str()).unwrap_or("")));
                    fs::read_to_string(&metadata_path).ok()
                };
                
                Some(FileItem {
                    file_name: file_name.clone(),
                    original_name,
                    file_size: metadata.len(),
                    creation_date_utc,
                    expires_at_utc,
                    file_type,
                    url: format!("/{}", file_name.to_string_lossy()),
                })
            })
        })
        .collect();
    Ok(HttpResponse::Ok().json(entries))
}

/// JSON API delete endpoint - reuses delete logic from server.rs
#[delete("/files/{file}")]
#[actix_web_grants::protect("TokenType::Delete", ty = TokenType, error = unauthorized_error)]
async fn api_delete(
    file: web::Path<String>,
    config: web::Data<RwLock<Config>>,
) -> Result<HttpResponse, Error> {
    let config = config
        .read()
        .map_err(|_| error::ErrorInternalServerError("cannot acquire config"))?;
    let path = util::glob_match_file(safe_path_join(&config.server.upload_path, &*file)?)?;
    if !path.is_file() || !path.exists() {
        return Ok(HttpResponse::NotFound().json(ErrorResponse {
            success: false,
            error: "file is not found or expired".to_string(),
        }));
    }
    match fs::remove_file(path) {
        Ok(_) => {
            info!("deleted file: {:?}", file.to_string());
            Ok(HttpResponse::Ok().json(DeleteResponse {
                success: true,
                message: "file deleted".to_string(),
            }))
        }
        Err(e) => {
            error!("cannot delete file: {}", e);
            Ok(HttpResponse::InternalServerError().json(ErrorResponse {
                success: false,
                error: "cannot delete file".to_string(),
            }))
        }
    }
}

/// JSON API version endpoint - reuses version logic from server.rs
#[get("/version")]
#[actix_web_grants::protect("TokenType::Auth", ty = TokenType, error = unauthorized_error)]
async fn api_version(config: web::Data<RwLock<Config>>) -> Result<HttpResponse, Error> {
    let config = config
        .read()
        .map_err(|_| error::ErrorInternalServerError("cannot acquire config"))?;
    if !config.server.expose_version.unwrap_or(false) {
        return Ok(HttpResponse::NotFound().json(ErrorResponse {
            success: false,
            error: "version endpoint not enabled".to_string(),
        }));
    }

    let version = env!("CARGO_PKG_VERSION");
    Ok(HttpResponse::Ok().json(VersionResponse {
        success: true,
        version: version.to_string(),
    }))
}

fn determine_file_type(filename: &str) -> String {
    let extension = filename.split('.').last().unwrap_or("").to_lowercase();
    match extension.as_str() {
        "md" | "markdown" => "markdown".to_string(),
        "txt" | "text" | "log" => "text".to_string(),
        "jpg" | "jpeg" | "png" | "gif" | "webp" | "svg" => "image".to_string(),
        "pdf" => "pdf".to_string(),
        _ => "other".to_string(),
    }
}

/// Configure JSON API routes with /api prefix
pub fn configure_api_routes(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/api")
            .service(api_upload)
            .service(api_list)
            .service(api_delete)
            .service(api_version)
            .wrap(GrantsMiddleware::with_extractor(extract_tokens))
            .wrap(
                ErrorHandlers::new().handler(StatusCode::UNAUTHORIZED, handle_unauthorized_error),
            ),
    );
}

/// Configure frontend SPA routes (optional)
pub fn configure_frontend_routes(cfg: &mut web::ServiceConfig) {
    cfg.service(
        Files::new("/static", "./frontend/build/static")
            .show_files_listing()
    )
    .default_service(web::get().to(spa_index));
}

/// Serves the React SPA static files
pub async fn spa_index() -> Result<NamedFile, Error> {
    let path: PathBuf = "./frontend/build/index.html".parse().unwrap();
    Ok(NamedFile::open(path)?)
}