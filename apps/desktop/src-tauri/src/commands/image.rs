//! Images pasted into a new session or a terminal. Claude Code reads an image from a file path,
//! so the window saves each one and puts its path in the prompt.

use std::fs;
use std::path::PathBuf;

use tauri::ipc::{InvokeBody, Request};

use super::CmdResult;

/// The image types Claude reads, by the extension the window sends.
const KINDS: [&str; 4] = ["png", "jpg", "gif", "webp"];
/// A screenshot is a few MB; anything far larger is not an image worth sending.
const MAX_BYTES: usize = 20 * 1024 * 1024;

/// Saves the raw bytes of one image and returns where. The extension comes in the `ext` header.
#[tauri::command]
pub fn image_save(request: Request<'_>) -> CmdResult<String> {
    let InvokeBody::Raw(bytes) = request.body() else { return Err("expected the image bytes".into()) };
    let ext = request.headers().get("ext").and_then(|v| v.to_str().ok()).unwrap_or("");
    if !KINDS.contains(&ext) {
        return Err(format!("not an image type Claude reads: {ext}"));
    }
    if bytes.len() > MAX_BYTES {
        return Err("the image is larger than 20 MB".into());
    }
    let path = new_image_path(ext)?;
    fs::write(&path, bytes).map_err(|e| e.to_string())?;
    Ok(path.to_string_lossy().into_owned())
}

/// A fresh file path for one image with extension `ext`, in a folder that exists.
pub(super) fn new_image_path(ext: &str) -> CmdResult<PathBuf> {
    let dir = dirs::cache_dir().ok_or("no cache folder")?.join("outerwordy").join("images");
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    Ok(dir.join(format!("{}.{ext}", uuid::Uuid::new_v4())))
}
