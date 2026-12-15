//! Explicitly selected, session-bound screenshots. No desktop fallback or video file.
mod detector;
pub mod evidence;
pub mod vision;
pub(crate) mod video;
#[cfg(target_os = "windows")]
mod ocr;

use crate::{audio::RecordingState, state::AppState};
use base64::{engine::general_purpose::STANDARD, Engine};
use serde::{Deserialize, Serialize};
use std::{
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, Mutex,
    },
};
use tauri::{AppHandle, Emitter, Runtime};

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Region {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}
impl Region {
    fn validate(&self) -> Result<(), String> {
        if [self.x, self.y, self.width, self.height]
            .iter()
            .any(|v| !v.is_finite())
            || self.x < 0.0
            || self.y < 0.0
            || self.width < 0.05
            || self.height < 0.05
            || self.x + self.width > 1.000001
            || self.y + self.height > 1.000001
        {
            return Err("Select a region within the preview (at least 5% wide and high).".into());
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum CaptureTarget {
    Window { window_id: u32, process_id: u32 },
    Monitor { monitor_id: u32 },
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Selection {
    pub target: CaptureTarget,
    pub region: Option<Region>,
}
#[derive(Clone, Serialize)]
pub struct Source {
    pub target: CaptureTarget,
    pub title: String,
    pub app: String,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Shot {
    pub id: String,
    pub filename: String,
    pub timestamp: f64,
    pub width: u32,
    pub height: u32,
}
#[derive(Default, Serialize, Deserialize)]
struct Manifest {
    version: u32,
    screenshots: Vec<Shot>,
}
#[derive(Clone, Default, Serialize)]
pub struct CaptureStatus {
    pub selection: Option<Selection>,
    pub running: bool,
    pub count: usize,
    pub warning: Option<String>,
}
struct Worker {
    cancel: Arc<AtomicBool>,
    thread: std::thread::JoinHandle<()>,
}
static SELECTION: Mutex<Option<Selection>> = Mutex::new(None);
static WORKER: Mutex<Option<Worker>> = Mutex::new(None);
static STATUS: Mutex<CaptureStatus> = Mutex::new(CaptureStatus {
    selection: None,
    running: false,
    count: 0,
    warning: None,
});
// Serializes attachment reads/deletions and manifest updates; never used by audio.
static FILES: Mutex<()> = Mutex::new(());

fn status<R: Runtime>(app: &AppHandle<R>, update: impl FnOnce(&mut CaptureStatus)) {
    let mut value = STATUS.lock().unwrap();
    update(&mut value);
    let _ = app.emit("screenshot-status", value.clone());
}

#[tauri::command]
pub fn screenshot_status() -> CaptureStatus {
    STATUS.lock().unwrap().clone()
}

#[tauri::command]
pub async fn screenshot_sources() -> Result<Vec<Source>, String> {
    tauri::async_runtime::spawn_blocking(native::sources)
        .await
        .map_err(|_| "Window discovery failed.")?
}

#[tauri::command]
pub async fn screenshot_preview(selection: Selection) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || native::preview(&selection))
        .await
        .map_err(|_| "Window preview failed.")?
}

#[tauri::command]
pub async fn screenshot_select<R: Runtime>(
    app: AppHandle<R>,
    selection: Option<Selection>,
) -> Result<(), String> {
    if crate::audio::recording_commands::is_recording().await {
        return Err("Stop recording before changing the screenshot source.".into());
    }
    if let Some(value) = &selection {
        if let Some(region) = &value.region {
            region.validate()?;
        }
        let value = value.clone();
        tauri::async_runtime::spawn_blocking(move || native::validate(&value))
            .await
            .map_err(|_| "Could not validate the selected window.")??;
    }
    *SELECTION.lock().unwrap() = selection.clone();
    status(&app, |s| {
        s.selection = selection;
        s.warning = None;
    });
    Ok(())
}

/// Called only after native audio startup succeeds, including the tray start path.
pub fn start<R: Runtime>(app: AppHandle<R>, folder: Option<PathBuf>, state: Arc<RecordingState>) {
    let selection = SELECTION.lock().unwrap().take();
    let Some(selection) = selection else {
        status(&app, |s| *s = CaptureStatus::default());
        return;
    };
    let Some(folder) = folder else {
        status(&app, |s| {
            s.selection = None;
            s.warning = Some(
                "Screenshots unavailable: the recording folder was not created. Audio continues."
                    .into(),
            );
        });
        return;
    };
    let mut worker = WORKER.lock().unwrap();
    if worker.is_some() {
        return;
    }
    let cancel = Arc::new(AtomicBool::new(false));
    let worker_cancel = cancel.clone();
    status(&app, |s| {
        s.selection = Some(selection.clone());
        s.running = true;
        s.count = 0;
        s.warning = None;
    });
    let thread = std::thread::spawn(move || {
        let result = native::run(&app, &selection, &folder, &state, &worker_cancel);
        status(&app, |s| {
            s.running = false;
            if let Err(message) = result {
                if !worker_cancel.load(Ordering::SeqCst) {
                    s.warning = Some(format!("Screenshots stopped: {message} Audio continues."));
                }
            }
        });
    });
    *worker = Some(Worker { cancel, thread });
}

/// Stop accepting frames immediately, without delaying the audio stop path.
pub fn cancel() {
    if let Some(worker) = WORKER.lock().unwrap().as_ref() {
        worker.cancel.store(true, Ordering::SeqCst);
    }
}

/// Joining is done off the async/audio threads after audio capture has stopped.
pub async fn stop() {
    let worker = WORKER.lock().unwrap().take();
    if let Some(worker) = worker {
        worker.cancel.store(true, Ordering::SeqCst);
        let _ = tauri::async_runtime::spawn_blocking(move || worker.thread.join()).await;
    }
    let mut value = STATUS.lock().unwrap();
    value.running = false;
    value.selection = None;
}

fn screenshot_dir(folder: &Path) -> Result<PathBuf, String> {
    let folder = folder
        .canonicalize()
        .map_err(|_| "Meeting folder is unavailable.")?;
    let dir = folder.join("screenshots");
    if dir.exists()
        && (std::fs::symlink_metadata(&dir)
            .map_err(|_| "Cannot inspect screenshot folder.")?
            .file_type()
            .is_symlink()
            || dir
                .canonicalize()
                .map_err(|_| "Cannot inspect screenshot folder.")?
                .parent()
                != Some(folder.as_path()))
    {
        return Err("Screenshot folder must be inside the meeting folder.".into());
    }
    Ok(dir)
}

fn read_manifest(dir: &Path) -> Result<Manifest, String> {
    let path = dir.join("manifest.json");
    if !path.exists() {
        return Ok(Manifest {
            version: 1,
            screenshots: vec![],
        });
    }
    if std::fs::symlink_metadata(&path)
        .map_err(|_| "Cannot read screenshot index.")?
        .file_type()
        .is_symlink()
    {
        return Err("Invalid screenshot index.".into());
    }
    let bytes = std::fs::read(path).map_err(|_| "Cannot read screenshot index.")?;
    serde_json::from_slice(&bytes).map_err(|_| "Screenshot index is damaged.".into())
}

fn write_manifest(dir: &Path, manifest: &Manifest) -> Result<(), String> {
    use std::io::Write;
    let mut file =
        tempfile::NamedTempFile::new_in(dir).map_err(|_| "Cannot create screenshot index.")?;
    file.write_all(
        &serde_json::to_vec_pretty(manifest).map_err(|_| "Cannot encode screenshot index.")?,
    )
    .map_err(|_| "Cannot write screenshot index (check disk space).")?;
    file.as_file()
        .sync_all()
        .map_err(|_| "Cannot save screenshot index.")?;
    file.persist(dir.join("manifest.json"))
        .map_err(|_| "Cannot save screenshot index.")?;
    Ok(())
}

fn image_path(dir: &Path, shot: &Shot) -> Result<PathBuf, String> {
    if shot.filename != format!("{}.png", shot.id) || uuid::Uuid::parse_str(&shot.id).is_err() {
        return Err("Invalid screenshot filename.".into());
    }
    let path = dir.join(&shot.filename);
    if path.exists()
        && std::fs::symlink_metadata(&path)
            .map_err(|_| "Cannot inspect screenshot.")?
            .file_type()
            .is_symlink()
    {
        return Err("Invalid screenshot file.".into());
    }
    Ok(path)
}

async fn meeting_folder(state: &AppState, meeting_id: &str) -> Result<Option<PathBuf>, String> {
    let row: Option<(Option<String>,)> =
        sqlx::query_as("SELECT folder_path FROM meetings WHERE id = ?")
            .bind(meeting_id)
            .fetch_optional(state.db_manager.pool())
            .await
            .map_err(|_| "Cannot load meeting.")?;
    let row = row.ok_or("Meeting not found.")?;
    Ok(row.0.map(PathBuf::from))
}

#[tauri::command]
pub async fn screenshot_list(
    state: tauri::State<'_, AppState>,
    meeting_id: String,
) -> Result<Vec<Shot>, String> {
    let Some(folder) = meeting_folder(&state, &meeting_id).await? else {
        return Ok(vec![]);
    };
    tauri::async_runtime::spawn_blocking(move || {
        let _guard = FILES.lock().unwrap();
        let dir = screenshot_dir(&folder)?;
        Ok(read_manifest(&dir)?.screenshots)
    })
    .await
    .map_err(|_| "Cannot load screenshots.")?
}

#[tauri::command]
pub async fn screenshot_image(
    state: tauri::State<'_, AppState>,
    meeting_id: String,
    screenshot_id: String,
    thumbnail: bool,
) -> Result<String, String> {
    let folder = meeting_folder(&state, &meeting_id)
        .await?
        .ok_or("Meeting has no recording folder.")?;
    tauri::async_runtime::spawn_blocking(move || {
        let _guard = FILES.lock().unwrap();
        let dir = screenshot_dir(&folder)?;
        let shot = read_manifest(&dir)?
            .screenshots
            .into_iter()
            .find(|s| s.id == screenshot_id)
            .ok_or("Screenshot not found.")?;
        native::read_image(&image_path(&dir, &shot)?, thumbnail)
    })
    .await
    .map_err(|_| "Cannot load screenshot.")?
}

#[tauri::command]
pub async fn screenshot_delete(
    state: tauri::State<'_, AppState>,
    meeting_id: String,
    screenshot_id: String,
) -> Result<(), String> {
    let folder = meeting_folder(&state, &meeting_id)
        .await?
        .ok_or("Meeting has no recording folder.")?;
    tauri::async_runtime::spawn_blocking(move || {
        let _guard = FILES.lock().unwrap();
        let dir = screenshot_dir(&folder)?;
        let mut manifest = read_manifest(&dir)?;
        let shot = manifest
            .screenshots
            .iter()
            .find(|s| s.id == screenshot_id)
            .ok_or("Screenshot not found.")?;
        let path = image_path(&dir, shot)?;
        evidence::remove_cache(&dir, &shot.id)?;
        if path.exists() {
            std::fs::remove_file(path).map_err(|_| "Cannot delete screenshot.")?;
        }
        manifest.screenshots.retain(|s| s.id != screenshot_id);
        write_manifest(&dir, &manifest)
    })
    .await
    .map_err(|_| "Cannot delete screenshot.")?
}

/// Deliberately removes only our indexed files, never recursively removes a meeting folder.
pub async fn delete_meeting_assets(state: &AppState, meeting_id: &str) -> Result<(), String> {
    let Some(folder) = meeting_folder(state, meeting_id).await? else {
        return Ok(());
    };
    if !folder.exists() {
        return Ok(());
    }
    tauri::async_runtime::spawn_blocking(move || {
        let _guard = FILES.lock().unwrap();
        let dir = screenshot_dir(&folder)?;
        if !dir.exists() {
            return Ok(());
        }
        let manifest = read_manifest(&dir)?;
        for shot in &manifest.screenshots { evidence::remove_cache(&dir, &shot.id)?; }
        let paths = manifest
            .screenshots
            .iter()
            .map(|s| image_path(&dir, s))
            .collect::<Result<Vec<_>, _>>()?;
        for path in paths {
            if path.exists() {
                std::fs::remove_file(path).map_err(|_| "Cannot delete meeting screenshots.")?;
            }
        }
        if dir.join("manifest.json").exists() {
            std::fs::remove_file(dir.join("manifest.json"))
                .map_err(|_| "Cannot delete screenshot index.")?;
        }
        // May contain unrelated files; leave those untouched.
        let _ = std::fs::remove_dir(dir);
        Ok(())
    })
    .await
    .map_err(|_| "Cannot delete meeting screenshots.")?
}

#[cfg(target_os = "windows")]
mod native;

#[cfg(not(target_os = "windows"))]
mod native {
    use super::*;
    fn unavailable<T>() -> Result<T, String> {
        Err("Screenshot capture is available in the Windows build.".into())
    }
    pub fn sources() -> Result<Vec<Source>, String> {
        unavailable()
    }
    pub fn validate(_: &Selection) -> Result<(), String> {
        unavailable()
    }
    pub fn preview(_: &Selection) -> Result<String, String> {
        unavailable()
    }
    pub fn read_image(_: &Path, _: bool) -> Result<String, String> {
        unavailable()
    }
    pub fn run<R: Runtime>(
        _: &AppHandle<R>,
        _: &Selection,
        _: &Path,
        _: &Arc<RecordingState>,
        _: &AtomicBool,
    ) -> Result<(), String> {
        unavailable()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn capture_target_is_explicit_and_required() {
        let monitor: Selection = serde_json::from_value(serde_json::json!({
            "target": {"kind": "monitor", "monitor_id": 42}, "region": null
        }))
        .unwrap();
        assert!(matches!(
            monitor.target,
            CaptureTarget::Monitor { monitor_id: 42 }
        ));
        assert!(serde_json::from_value::<Selection>(serde_json::json!({"region": null})).is_err());
        assert!(serde_json::from_value::<Selection>(
            serde_json::json!({"target": {"kind": "monitor", "window_id": 42}})
        )
        .is_err());
    }
    #[tokio::test]
    async fn cancel_is_immediate_and_stop_joins_inflight_work() {
        let cancel_flag = Arc::new(AtomicBool::new(false));
        let finished = Arc::new(AtomicBool::new(false));
        let thread_finished = finished.clone();
        let (release, receiver) = std::sync::mpsc::channel();
        let thread = std::thread::spawn(move || {
            let _ = receiver.recv();
            thread_finished.store(true, Ordering::SeqCst);
        });
        *WORKER.lock().unwrap() = Some(Worker {
            cancel: cancel_flag.clone(),
            thread,
        });
        cancel();
        assert!(cancel_flag.load(Ordering::SeqCst));
        assert!(!finished.load(Ordering::SeqCst));
        assert!(WORKER.lock().unwrap().is_some());
        release.send(()).unwrap();
        stop().await;
        assert!(finished.load(Ordering::SeqCst));
        assert!(WORKER.lock().unwrap().is_none());
    }

    #[test]
    fn rejects_invalid_regions_and_paths() {
        assert!(Region {
            x: f64::NAN,
            y: 0.0,
            width: 1.0,
            height: 1.0
        }
        .validate()
        .is_err());
        assert!(Region {
            x: 0.9,
            y: 0.0,
            width: 0.2,
            height: 1.0
        }
        .validate()
        .is_err());
        assert!(Region {
            x: 0.0,
            y: 0.0,
            width: 1.0,
            height: 1.0
        }
        .validate()
        .is_ok());
        let shot = Shot {
            id: "../private".into(),
            filename: "../private.png".into(),
            timestamp: 0.0,
            width: 1,
            height: 1,
        };
        assert!(image_path(Path::new("."), &shot).is_err());
    }
    #[test]
    fn manifest_roundtrip_and_removal() {
        let dir = tempfile::tempdir().unwrap();
        let manifest = Manifest {
            version: 1,
            screenshots: vec![Shot {
                id: uuid::Uuid::new_v4().to_string(),
                filename: "test.png".into(),
                timestamp: 12.5,
                width: 1280,
                height: 720,
            }],
        };
        write_manifest(dir.path(), &manifest).unwrap();
        assert_eq!(
            read_manifest(dir.path()).unwrap().screenshots[0].timestamp,
            12.5
        );
        write_manifest(dir.path(), &Manifest::default()).unwrap();
        assert!(read_manifest(dir.path()).unwrap().screenshots.is_empty());
    }
}
