use super::*;
use sha2::{Digest, Sha256};
use tokio_util::sync::CancellationToken;

pub const MAX_CROPS: usize = 40;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CropEvidence {
    pub reference: String,
    pub screenshot_id: String,
    pub timestamp: f64,
    pub text: String,
    pub ocr_available: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub visual: Option<super::vision::Review>,
}

#[derive(Clone, Debug, Default)]
pub struct ScreenEvidence {
    pub total_crops: usize,
    pub crops: Vec<CropEvidence>,
    pub vision_model: Option<String>,
    pub assessed_crops: usize,
    pub rejected_crops: usize,
    pub corrections: Vec<super::vision::Correction>,
}

#[derive(Serialize, Deserialize)]
struct OcrCache {
    source_sha256: String,
    text: String,
}

/// Cover the full meeting and retain the first and last crop within a bounded context.
pub fn sample_indices(total: usize, limit: usize) -> Vec<usize> {
    if total <= limit {
        return (0..total).collect();
    }
    if limit == 0 {
        return vec![];
    }
    if limit == 1 {
        return vec![0];
    }
    (0..limit).map(|i| i * (total - 1) / (limit - 1)).collect()
}

pub async fn prepare(
    pool: &sqlx::SqlitePool,
    meeting_id: &str,
    cancellation: &CancellationToken,
) -> Result<ScreenEvidence, String> {
    let folder: Option<(Option<String>,)> =
        sqlx::query_as("SELECT folder_path FROM meetings WHERE id = ?")
            .bind(meeting_id)
            .fetch_optional(pool)
            .await
            .map_err(|_| "Could not look up screen evidence.")?;
    let Some((Some(folder),)) = folder else {
        return Ok(ScreenEvidence::default());
    };
    let cancellation = cancellation.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let dir = screenshot_dir(Path::new(&folder))?;
        let manifest = {
            let _guard = FILES.lock().unwrap();
            read_manifest(&dir)?
        };
        let total_crops = manifest.screenshots.len();
        let mut result = ScreenEvidence {
            total_crops,
            crops: vec![],
            ..Default::default()
        };
        for index in sample_indices(total_crops, MAX_CROPS) {
            if cancellation.is_cancelled() {
                return Err("Summary generation cancelled.".into());
            }
            let shot = &manifest.screenshots[index];
            // Lock only image/cache IO, never the recording or audio state.
            let (text, available) = match read_or_recognize(&dir, shot) {
                Ok(text) => (text, true),
                Err(_) => (String::new(), false),
            };
            result.crops.push(CropEvidence {
                reference: format!("S{:03}", index + 1),
                screenshot_id: shot.id.clone(),
                timestamp: shot.timestamp,
                text: text.chars().take(2000).collect(),
                ocr_available: available,
                visual: None,
            });
        }
        Ok(result)
    })
    .await
    .map_err(|_| "Local screen evidence preparation failed.")?
}

fn read_or_recognize(dir: &Path, shot: &Shot) -> Result<String, String> {
    let path = image_path(dir, shot)?;
    if std::fs::metadata(&path)
        .map_err(|_| "Screenshot is unavailable.")?
        .len()
        > 64 * 1024 * 1024
    {
        return Err("Screenshot is too large for OCR.".into());
    }
    let bytes = std::fs::read(&path).map_err(|_| "Screenshot is unavailable.")?;
    let hash = format!("{:x}", Sha256::digest(&bytes));
    let cache_dir = dir.join("ocr");
    if cache_dir.exists()
        && std::fs::symlink_metadata(&cache_dir)
            .map_err(|_| "Cannot inspect OCR cache.")?
            .file_type()
            .is_symlink()
    {
        return Err("Invalid OCR cache directory.".into());
    }
    let cache_path = cache_dir.join(format!("{}.json", shot.id));
    {
        let _guard = FILES.lock().unwrap();
        if cache_path.exists()
            && !std::fs::symlink_metadata(&cache_path)
                .map_err(|_| "Cannot inspect OCR cache.")?
                .file_type()
                .is_symlink()
        {
            if let Ok(cache) = std::fs::read(&cache_path)
                .ok()
                .and_then(|bytes| serde_json::from_slice::<OcrCache>(&bytes).ok())
                .ok_or(())
            {
                if cache.source_sha256 == hash {
                    return Ok(cache.text);
                }
            }
        }
    }
    #[cfg(target_os = "windows")]
    let text = super::ocr::recognize(&path)?;
    #[cfg(not(target_os = "windows"))]
    let text: String = {
        return Err("Local screen OCR is only available in the Windows build.".into());
    };
    let text = text.replace('\0', "");
    let _guard = FILES.lock().unwrap();
    if !path.exists() {
        return Err("The screenshot was deleted during OCR.".into());
    }
    std::fs::create_dir_all(&cache_dir).map_err(|_| "Cannot save local OCR cache.")?;
    let cache = OcrCache {
        source_sha256: hash,
        text: text.clone(),
    };
    use std::io::Write;
    let mut temporary =
        tempfile::NamedTempFile::new_in(&cache_dir).map_err(|_| "Cannot create OCR cache.")?;
    temporary
        .write_all(&serde_json::to_vec(&cache).map_err(|_| "Cannot encode OCR cache.")?)
        .map_err(|_| "Cannot write OCR cache.")?;
    temporary
        .persist(cache_path)
        .map_err(|_| "Cannot save OCR cache.")?;
    Ok(text)
}

pub fn remove_cache(dir: &Path, id: &str) -> Result<(), String> {
    if uuid::Uuid::parse_str(id).is_err() {
        return Err("Invalid crop identifier.".into());
    }
    let vision_dir = dir.join("vision");
    if vision_dir.exists() {
        if std::fs::symlink_metadata(&vision_dir).map_err(|_| "Cannot inspect image analysis folder.")?.file_type().is_symlink() {
            return Err("Invalid image analysis folder.".into());
        }
        for name in [format!("{id}.json"), format!("{id}.crop.json"), "transcript-corrections.json".into()] {
            let path=vision_dir.join(name);
            if path.exists(){ std::fs::remove_file(path).map_err(|_|"Cannot remove image analysis.")?; }
        }
        let _=std::fs::remove_dir(vision_dir);
    }
    let cache_dir = dir.join("ocr");
    if !cache_dir.exists() {
        return Ok(());
    }
    if std::fs::symlink_metadata(&cache_dir)
        .map_err(|_| "Cannot inspect OCR cache.")?
        .file_type()
        .is_symlink()
    {
        return Err("Invalid OCR cache directory.".into());
    }
    let path = cache_dir.join(format!("{id}.json"));
    if path.exists() {
        std::fs::remove_file(path).map_err(|_| "Cannot delete crop OCR text.")?;
    }
    let _ = std::fs::remove_dir(cache_dir);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn context_sampling_covers_start_and_end_without_duplicates() {
        assert_eq!(sample_indices(4, 40), vec![0, 1, 2, 3]);
        let indices = sample_indices(400, 40);
        assert_eq!(indices.len(), 40);
        assert_eq!(indices[0], 0);
        assert_eq!(indices[39], 399);
        assert!(indices.windows(2).all(|w| w[0] < w[1]));
        assert!(sample_indices(4, 0).is_empty());
    }
}
