//! Local voice clustering. Labels identify clusters within a meeting, not people.
use crate::{audio::media_import, state::AppState};
use anyhow::{anyhow, Result};
use serde::{Deserialize, Serialize};
use std::{
    collections::HashMap,
    io::{Read, Seek, SeekFrom},
    path::{Path, PathBuf},
    process::Stdio,
    sync::{
        atomic::{AtomicBool, Ordering},
        Mutex,
    },
    time::Duration,
};
use tauri::{Emitter, Manager, Runtime};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Turn {
    pub start: f64,
    pub end: f64,
    pub speaker: String,
}

pub fn parse_turns(text: &str) -> Vec<Turn> {
    let pattern =
        regex::Regex::new(r"(?m)^\s*(\d+(?:\.\d+)?)\s+--\s+(\d+(?:\.\d+)?)\s+(speaker_\d+)\s*$")
            .unwrap();
    let mut names = HashMap::new();
    pattern
        .captures_iter(text)
        .filter_map(|c| {
            let start = c[1].parse::<f64>().ok()?;
            let end = c[2].parse::<f64>().ok()?;
            if !start.is_finite() || !end.is_finite() || end <= start {
                return None;
            }
            let next = names.len() + 1;
            let speaker = names
                .entry(c[3].to_string())
                .or_insert_with(|| format!("Speaker {next}"))
                .clone();
            Some(Turn {
                start,
                end,
                speaker,
            })
        })
        .collect()
}

pub fn label_for(start: f64, end: f64, turns: &[Turn]) -> Option<String> {
    if !start.is_finite() || !end.is_finite() || end <= start {
        return None;
    }
    let mut overlap: HashMap<&str, f64> = HashMap::new();
    for turn in turns {
        let seconds = end.min(turn.end) - start.max(turn.start);
        if seconds > 0.0 {
            *overlap.entry(&turn.speaker).or_default() += seconds;
        }
    }
    let mut sorted: Vec<_> = overlap.into_iter().collect();
    sorted.sort_by(|a, b| b.1.total_cmp(&a.1));
    let &(winner, seconds) = sorted.first()?;
    let covered: f64 = sorted.iter().map(|(_, amount)| amount).sum();
    if sorted
        .get(1)
        .is_some_and(|(_, other)| *other / covered > 0.2)
    {
        return Some("Multiple / unclear speakers".into());
    }
    if seconds < 0.2 || seconds / (end - start) < 0.35 {
        return Some("Speaker unclear".into());
    }
    Some(winner.to_string())
}

pub fn split_speech(
    segment: &crate::audio::vad::SpeechSegment,
    turns: &[Turn],
) -> Vec<crate::audio::vad::SpeechSegment> {
    let start = segment.start_timestamp_ms / 1000.0;
    let end = segment.end_timestamp_ms / 1000.0;
    let mut cuts = vec![0usize, segment.samples.len()];
    for turn in turns {
        for boundary in [turn.start, turn.end] {
            if boundary > start && boundary < end {
                cuts.push(((boundary - start) * 16000.0).round() as usize);
            }
        }
    }
    cuts.sort_unstable();
    cuts.dedup();
    // Ignore boundaries within 150ms of the preceding one; keep every original sample.
    let mut merged = vec![0];
    for cut in cuts.into_iter().skip(1) {
        if cut == segment.samples.len() || cut.saturating_sub(*merged.last().unwrap()) >= 2400 {
            merged.push(cut.min(segment.samples.len()));
        }
    }
    merged
        .windows(2)
        .filter(|w| w[1] > w[0])
        .map(|w| crate::audio::vad::SpeechSegment {
            samples: segment.samples[w[0]..w[1]].to_vec(),
            start_timestamp_ms: segment.start_timestamp_ms + w[0] as f64 / 16.0,
            end_timestamp_ms: segment.start_timestamp_ms + w[1] as f64 / 16.0,
            confidence: segment.confidence,
        })
        .collect()
}

pub fn runtime_dir() -> Result<PathBuf> {
    #[cfg(test)]
    if let Ok(path) = std::env::var("MEETILY_DIARIZATION_RUNTIME") {
        return Ok(path.into());
    }
    let installed = std::env::current_exe()?
        .parent()
        .ok_or_else(|| anyhow!("Application folder unavailable."))?
        .join("diarization");
    if installed
        .join("sherpa-onnx-offline-speaker-diarization.exe")
        .is_file()
    {
        return Ok(installed);
    }
    #[cfg(debug_assertions)]
    let development = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../local-runtime/diarization");
    #[cfg(debug_assertions)]
    if development
        .join("sherpa-onnx-offline-speaker-diarization.exe")
        .is_file()
    {
        return Ok(development);
    }
    Err(anyhow!("Local speaker models are not installed. Install the complete Meetily update or turn off voice separation for this import."))
}

pub fn analyze(
    source: &Path,
    expected: Option<u32>,
    cancel: &AtomicBool,
    progress: impl Fn(u32),
) -> Result<Vec<Turn>> {
    if expected.is_some_and(|n| n > 32) {
        return Err(anyhow!(
            "Expected speakers must be between 1 and 32, or blank for automatic detection."
        ));
    }
    let runtime = runtime_dir()?;
    let folder = tempfile::tempdir()?;
    let wav = folder.path().join("voices.wav");
    media_import::extract_audio(&media_import::ffmpeg()?, source, &wav, cancel)?;
    let stdout = tempfile::NamedTempFile::new()?;
    let stderr = tempfile::NamedTempFile::new()?;
    let mut process = media_import::Process(
        media_import::local_command(&runtime.join("sherpa-onnx-offline-speaker-diarization.exe"))
            .arg(format!(
                "--segmentation.pyannote-model={}",
                runtime.join("segmentation-model.onnx").display()
            ))
            .arg(format!(
                "--embedding.model={}",
                runtime.join("embedding.onnx").display()
            ))
            .args([
                "--segmentation.num-threads=2",
                "--embedding.num-threads=2",
                "--clustering.cluster-threshold=0.65",
            ])
            .arg(format!(
                "--clustering.num-clusters={}",
                expected.filter(|n| *n > 0).map(|n| n as i32).unwrap_or(-1)
            ))
            .arg(&wav)
            .stdout(stdout.reopen()?)
            .stderr(stderr.reopen()?)
            .spawn()?,
    );
    let mut stderr_reader = stderr.reopen()?;
    let mut last = 0;
    let pattern = regex::Regex::new(r"progress\s+(\d+(?:\.\d+)?)%").unwrap();
    loop {
        if cancel.load(Ordering::SeqCst) {
            return Err(anyhow!("Speaker separation cancelled"));
        }
        let mut text = String::new();
        stderr_reader.read_to_string(&mut text)?;
        if let Some(c) = pattern.captures_iter(&text).last() {
            let percent = c[1].parse::<f64>().unwrap_or(0.0).clamp(0.0, 100.0) as u32;
            if percent > last {
                progress(percent);
                last = percent;
            }
        }
        if let Some(status) = process.0.try_wait()? {
            if !status.success() {
                return Err(anyhow!("Local voice separation failed. Check the recording and local model installation."));
            }
            break;
        }
        std::thread::sleep(Duration::from_millis(150));
    }
    let mut stdout = stdout.reopen()?;
    stdout.seek(SeekFrom::Start(0))?;
    let mut text = String::new();
    stdout.take(16 * 1024 * 1024).read_to_string(&mut text)?;
    let turns = parse_turns(&text);
    let mut cache = tempfile::NamedTempFile::new_in(
        source
            .parent()
            .ok_or_else(|| anyhow!("Recording folder unavailable."))?,
    )?;
    use std::io::Write;
    cache.write_all(&serde_json::to_vec(
        &serde_json::json!({"version":1,"turns":turns}),
    )?)?;
    cache.persist(source.parent().unwrap().join("speaker_turns.json"))?;
    progress(100);
    Ok(turns)
}

#[derive(Clone, Default, Serialize)]
pub struct Status {
    pub meeting_id: Option<String>,
    pub running: bool,
    pub progress: u32,
    pub error: Option<String>,
}
static STATUS: Mutex<Status> = Mutex::new(Status {
    meeting_id: None,
    running: false,
    progress: 0,
    error: None,
});
static CANCEL: AtomicBool = AtomicBool::new(false);

#[tauri::command]
pub fn speaker_status() -> Status {
    STATUS.lock().unwrap().clone()
}
#[tauri::command]
pub fn cancel_speaker_separation() {
    CANCEL.store(true, Ordering::SeqCst);
}

#[tauri::command]
pub async fn start_speaker_separation<R: Runtime>(
    app: tauri::AppHandle<R>,
    state: tauri::State<'_, AppState>,
    meeting_id: String,
    expected: Option<u32>,
) -> Result<(), String> {
    let folder: Option<(Option<String>,)> =
        sqlx::query_as("SELECT folder_path FROM meetings WHERE id = ?")
            .bind(&meeting_id)
            .fetch_optional(state.db_manager.pool())
            .await
            .map_err(|_| "Cannot read meeting.")?;
    let folder = folder
        .and_then(|row| row.0)
        .ok_or("This meeting has no saved recording.")?;
    let source = crate::audio::retranscription::find_audio_file(Path::new(&folder))
        .map_err(|_| "No saved audio was found.")?;
    runtime_dir().map_err(|e| e.to_string())?;
    {
        let mut status = STATUS.lock().unwrap();
        if status.running {
            return Err(
                "Voice separation is already running. You may leave this page while it completes."
                    .into(),
            );
        }
        *status = Status {
            meeting_id: Some(meeting_id.clone()),
            running: true,
            progress: 0,
            error: None,
        };
    }
    CANCEL.store(false, Ordering::SeqCst);
    let pool = state.db_manager.pool().clone();
    tauri::async_runtime::spawn(async move {
        let result = tauri::async_runtime::spawn_blocking(move || {
            analyze(&source, expected, &CANCEL, |p| {
                STATUS.lock().unwrap().progress = p
            })
        })
        .await;
        let result = match result {
            Ok(Ok(turns)) => apply_labels(&pool, &meeting_id, &turns).await,
            Ok(Err(e)) => Err(e),
            Err(_) => Err(anyhow!("Voice separation worker failed.")),
        };
        let mut status = STATUS.lock().unwrap();
        status.running = false;
        status.error = result.err().map(|e| e.to_string());
        let _ = app.emit("speaker-separation-complete", status.clone());
    });
    Ok(())
}

async fn apply_labels(pool: &sqlx::SqlitePool, meeting: &str, turns: &[Turn]) -> Result<()> {
    let rows: Vec<(String, Option<f64>, Option<f64>)> = sqlx::query_as(
        "SELECT id,audio_start_time,audio_end_time FROM transcripts WHERE meeting_id = ?",
    )
    .bind(meeting)
    .fetch_all(pool)
    .await?;
    let mut tx = pool.begin().await?;
    for (id, start, end) in rows {
        let label = start.zip(end).and_then(|(s, e)| label_for(s, e, turns));
        sqlx::query("UPDATE transcripts SET speaker = ? WHERE id = ? AND meeting_id = ?")
            .bind(label)
            .bind(id)
            .bind(meeting)
            .execute(&mut *tx)
            .await?;
    }
    tx.commit().await?;
    Ok(())
}

#[tauri::command]
pub async fn list_meeting_speakers(
    state: tauri::State<'_, AppState>,
    meeting_id: String,
) -> Result<Vec<String>, String> {
    let rows: Vec<(String,)> = sqlx::query_as("SELECT DISTINCT speaker FROM transcripts WHERE meeting_id = ? AND speaker IS NOT NULL ORDER BY speaker").bind(meeting_id).fetch_all(state.db_manager.pool()).await.map_err(|_| "Cannot read speaker names.")?;
    Ok(rows.into_iter().map(|r| r.0).collect())
}
#[tauri::command]
pub async fn rename_meeting_speaker(
    state: tauri::State<'_, AppState>,
    meeting_id: String,
    old_name: String,
    new_name: String,
) -> Result<(), String> {
    let name = new_name.trim();
    if name.is_empty() || name.chars().count() > 80 || name.chars().any(char::is_control) {
        return Err("Enter a speaker name of 1-80 characters.".into());
    }
    sqlx::query("UPDATE transcripts SET speaker = ? WHERE meeting_id = ? AND speaker = ?")
        .bind(name)
        .bind(meeting_id)
        .bind(old_name)
        .execute(state.db_manager.pool())
        .await
        .map_err(|_| "Cannot save the speaker name.")?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[tokio::test]
    async fn speaker_names_survive_api_roundtrip_and_are_scoped_to_the_meeting() {
        let root = tempfile::tempdir().unwrap();
        let path = root
            .path()
            .join("speakers.sqlite")
            .to_string_lossy()
            .to_string();
        let database =
            crate::database::manager::DatabaseManager::new(&path, "missing-synthetic-database")
                .await
                .unwrap();
        let pool = database.pool().clone();
        for meeting in ["one", "two"] {
            sqlx::query("INSERT INTO meetings(id,title,created_at,updated_at) VALUES(?,?,datetime('now'),datetime('now'))")
                .bind(meeting).bind("Synthetic speaker scope").execute(&pool).await.unwrap();
            sqlx::query("INSERT INTO transcripts(id,meeting_id,transcript,timestamp,audio_start_time,audio_end_time) VALUES(?,?,?,datetime('now'),0,2)")
                .bind(format!("t-{meeting}")).bind(meeting).bind("Synthetic speech").execute(&pool).await.unwrap();
            apply_labels(&pool, meeting, &parse_turns("0.0 -- 2.0 speaker_00"))
                .await
                .unwrap();
        }
        let app = tauri::test::mock_builder()
            .manage(AppState {
                db_manager: database,
            })
            .build(tauri::test::mock_context(tauri::test::noop_assets()))
            .unwrap();
        rename_meeting_speaker(app.state(), "one".into(), "Speaker 1".into(), "Maya".into())
            .await
            .unwrap();
        let first = crate::api::api::api_get_meeting_transcripts(
            app.handle().clone(),
            "one".into(),
            10,
            0,
            app.state(),
        )
        .await
        .unwrap();
        let second = crate::api::api::api_get_meeting_transcripts(
            app.handle().clone(),
            "two".into(),
            10,
            0,
            app.state(),
        )
        .await
        .unwrap();
        assert_eq!(first.transcripts[0].speaker.as_deref(), Some("Maya"));
        assert_eq!(second.transcripts[0].speaker.as_deref(), Some("Speaker 1"));
        drop(app);
        pool.close().await;
    }
    #[test]
    fn labels_turns_and_marks_mixed_speech() {
        let turns = parse_turns(
            "0.00 -- 3.00 speaker_07\n3.00 -- 5.00 speaker_02\n5.00 -- 8.00 speaker_07\n",
        );
        assert_eq!(label_for(0.0, 2.0, &turns).as_deref(), Some("Speaker 1"));
        assert_eq!(label_for(3.0, 5.0, &turns).as_deref(), Some("Speaker 2"));
        assert_eq!(
            label_for(2.0, 4.0, &turns).as_deref(),
            Some("Multiple / unclear speakers")
        );
        assert!(label_for(20.0, 21.0, &turns).is_none());
        let speech = crate::audio::vad::SpeechSegment {
            samples: vec![0.0; 128000],
            start_timestamp_ms: 0.0,
            end_timestamp_ms: 8000.0,
            confidence: 0.9,
        };
        let split = split_speech(&speech, &turns);
        assert_eq!(split.iter().map(|s| s.samples.len()).sum::<usize>(), 128000);
        assert_eq!(split.len(), 3);
    }
    #[test]
    #[ignore = "requires installed local diarization runtime and synthetic WAV"]
    fn recognizes_synthetic_voice_locally() {
        let source = PathBuf::from(std::env::var("MEETILY_TEST_DIARIZATION_WAV").unwrap());
        let turns = analyze(&source, None, &AtomicBool::new(false), |_| {}).unwrap();
        assert!(!turns.is_empty());
        assert!(turns.iter().all(|t| t.end > t.start));
        let names: std::collections::HashSet<_> = turns.iter().map(|t| &t.speaker).collect();
        assert_eq!(
            names.len(),
            2,
            "Synthetic David/Zira/David fixture should yield two distinct voices"
        );
        assert_eq!(
            turns.first().unwrap().speaker,
            turns.last().unwrap().speaker
        );
        assert!(analyze(&source, None, &AtomicBool::new(true), |_| {})
            .unwrap_err()
            .to_string()
            .contains("cancelled"));
    }
}
