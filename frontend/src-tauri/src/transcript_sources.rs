//! User-selected local transcript libraries and local topic grouping.
use crate::state::AppState;
use chrono::{DateTime, Local, NaiveDateTime, TimeZone, Utc};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use sqlx::SqlitePool;
use std::{
    collections::{HashMap, HashSet},
    path::{Path, PathBuf},
    time::{Duration, SystemTime},
};
use tauri::{AppHandle, Emitter, Manager};

static SYNC: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());
fn hash(value: &[u8]) -> String {
    format!("{:x}", Sha256::digest(value))
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Source {
    pub id: String,
    pub name: String,
    pub path: String,
    pub enabled: bool,
    pub kind: String,
}
#[derive(Clone, Serialize, Deserialize)]
pub struct SourceSettings {
    pub sources: Vec<Source>,
    pub auto_sync: bool,
    pub grouping_enabled: bool,
    pub grouping_threshold: f64,
}
fn defaults(app: &AppHandle) -> SourceSettings {
    let zoom = app
        .path()
        .document_dir()
        .ok()
        .map(|p| p.join("Zoom").to_string_lossy().to_string())
        .unwrap_or_default();
    SourceSettings {
        sources: vec![
            Source {
                id: "zoom".into(),
                name: "Zoom transcripts".into(),
                path: zoom,
                enabled: false,
                kind: "zoom".into(),
            },
            Source {
                id: "custom".into(),
                name: "Custom transcripts".into(),
                path: String::new(),
                enabled: false,
                kind: "custom".into(),
            },
        ],
        auto_sync: true,
        grouping_enabled: true,
        grouping_threshold: 0.20,
    }
}
fn settings_path(app: &AppHandle) -> Result<PathBuf, String> {
    Ok(app
        .path()
        .app_data_dir()
        .map_err(|_| "Cannot locate source settings.")?
        .join("transcript-sources.json"))
}
fn load(app: &AppHandle) -> Result<SourceSettings, String> {
    let p = settings_path(app)?;
    if !p.exists() {
        return Ok(defaults(app));
    }
    let value = serde_json::from_slice(
        &std::fs::read(p).map_err(|_| "Cannot read transcript source settings.")?,
    )
    .map_err(|_| "Transcript source settings are damaged.")?;
    validate(&value)?;
    Ok(value)
}
fn validate(value: &SourceSettings) -> Result<(), String> {
    if value.sources.len() > 8
        || !value.grouping_threshold.is_finite()
        || !(0.10..=0.50).contains(&value.grouping_threshold)
    {
        return Err("Invalid source or grouping settings.".into());
    }
    let mut ids = HashSet::new();
    for s in &value.sources {
        if s.id.is_empty()
            || s.id.len() > 80
            || !ids.insert(&s.id)
            || s.name.trim().is_empty()
            || s.name.len() > 100
            || !["zoom", "custom"].contains(&s.kind.as_str())
        {
            return Err("Invalid transcript source.".into());
        }
        if s.enabled && (s.path.trim().is_empty() || !Path::new(&s.path).is_absolute()) {
            return Err("Choose an absolute folder path for every enabled source.".into());
        }
    }
    Ok(())
}
async fn schema(pool: &SqlitePool) -> Result<(), String> {
    for sql in ["CREATE TABLE IF NOT EXISTS source_imports (path_key TEXT PRIMARY KEY, source_id TEXT NOT NULL, content_hash TEXT NOT NULL, meeting_id TEXT NOT NULL, imported_at TEXT NOT NULL)","CREATE INDEX IF NOT EXISTS source_imports_content ON source_imports(content_hash)","CREATE TABLE IF NOT EXISTS conversation_groups (meeting_id TEXT PRIMARY KEY, group_id TEXT NOT NULL, label TEXT NOT NULL)"] {sqlx::query(sql).execute(pool).await.map_err(|_|"Cannot initialize transcript library.")?;}
    Ok(())
}
#[tauri::command]
pub fn transcript_source_settings(app: AppHandle) -> Result<SourceSettings, String> {
    load(&app)
}
#[tauri::command]
pub async fn select_transcript_source_folder(app: AppHandle) -> Result<Option<String>, String> {
    use tauri_plugin_dialog::DialogExt;
    tauri::async_runtime::spawn_blocking(move || {
        app.dialog()
            .file()
            .blocking_pick_folder()
            .map(|p| p.to_string())
    })
    .await
    .map_err(|_| "Folder selection failed.".into())
}
#[tauri::command]
pub fn save_transcript_source_settings(
    app: AppHandle,
    settings: SourceSettings,
) -> Result<(), String> {
    validate(&settings)?;
    let p = settings_path(&app)?;
    std::fs::create_dir_all(p.parent().unwrap()).map_err(|_| "Cannot save source settings.")?;
    use std::io::Write;
    let mut f = tempfile::NamedTempFile::new_in(p.parent().unwrap())
        .map_err(|_| "Cannot save source settings.")?;
    f.write_all(&serde_json::to_vec_pretty(&settings).map_err(|_| "Invalid source settings.")?)
        .map_err(|_| "Cannot save source settings.")?;
    f.persist(p).map_err(|_| "Cannot save source settings.")?;
    let _ = app.emit("transcript-sources-settings-changed", ());
    Ok(())
}

#[derive(Clone, Debug)]
struct Segment {
    text: String,
    speaker: Option<String>,
    start: Option<f64>,
    end: Option<f64>,
    stamp: String,
}
fn seconds(value: &str) -> Option<f64> {
    let cleaned = value.trim().replace(',', ".");
    let parts: Vec<_> = cleaned.split(':').collect();
    if !(2..=3).contains(&parts.len()) {
        return None;
    }
    let v: Vec<f64> = parts
        .iter()
        .map(|p| p.parse::<f64>().ok())
        .collect::<Option<_>>()?;
    if v.iter().any(|x| !x.is_finite() || *x < 0.0)
        || v[v.len() - 1] >= 60.0
        || (v.len() == 3 && v[1] >= 60.0)
    {
        return None;
    }
    Some(if v.len() == 3 {
        v[0] * 3600.0 + v[1] * 60.0 + v[2]
    } else {
        v[0] * 60.0 + v[1]
    })
}
fn clean_caption(value: &str) -> String {
    let mut text = String::new();
    let mut tag = false;
    for c in value.chars() {
        match c {
            '<' => tag = true,
            '>' => tag = false,
            _ if !tag => text.push(c),
            _ => {}
        }
    }
    text.replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&nbsp;", " ")
        .trim()
        .to_string()
}
fn speaker_text(text: &str) -> (Option<String>, String) {
    if text.starts_with("<v ") {
        if let Some((name, rest)) = text[3..].split_once('>') {
            return (Some(name.trim().to_string()), clean_caption(rest));
        }
    }
    let text = clean_caption(text);
    if let Some((name, rest)) = text.split_once(": ") {
        if !name.is_empty() && name.len() < 100 && !name.contains(['\n', '/']) && !rest.is_empty() {
            return (Some(name.to_string()), rest.to_string());
        }
    }
    (None, text)
}
fn parse(text: &str, extension: &str) -> Result<Vec<Segment>, String> {
    let text = text
        .trim_start_matches('\u{feff}')
        .replace("\r\n", "\n")
        .replace('\r', "\n");
    let mut result = vec![];
    if matches!(extension, "vtt" | "srt") || text.starts_with("WEBVTT") {
        for block in text.split("\n\n") {
            let lines: Vec<_> = block.lines().collect();
            if lines
                .first()
                .is_some_and(|l| l.starts_with("NOTE") || l.starts_with("STYLE"))
            {
                continue;
            }
            let Some(index) = lines.iter().position(|l| l.contains("-->")) else {
                continue;
            };
            let (start, end) = lines[index].split_once("-->").unwrap();
            let Some(start) = seconds(start) else {
                continue;
            };
            let Some(end) = seconds(end.split_whitespace().next().unwrap_or("")) else {
                continue;
            };
            if end < start {
                continue;
            }
            let (speaker, content) = speaker_text(&lines[index + 1..].join(" "));
            if !content.is_empty() {
                result.push(Segment {
                    text: content,
                    speaker,
                    start: Some(start),
                    end: Some(end),
                    stamp: format!("{start:.3}"),
                });
            }
        }
    } else {
        let mut active: Option<Segment> = None;
        let mut first = None;
        let mut previous = 0.0;
        let mut day = 0.0;
        for line in text.lines() {
            let line = line.trim();
            let header = line
                .strip_prefix('[')
                .and_then(|s| s.split_once(']'))
                .and_then(|(who, time)| seconds(time.trim()).map(|t| (who.trim(), t, time.trim())));
            if let Some((who, clock, stamp)) = header {
                if let Some(s) = active.take() {
                    if !s.text.trim().is_empty() {
                        result.push(s);
                    }
                }
                if clock + day < previous - 43200.0 {
                    day += 86400.0;
                }
                let t = clock + day;
                previous = t;
                let origin = *first.get_or_insert(t);
                active = Some(Segment {
                    text: String::new(),
                    speaker: if who.is_empty() {
                        None
                    } else {
                        Some(who.to_string())
                    },
                    start: Some((t - origin).max(0.0)),
                    end: None,
                    stamp: stamp.to_string(),
                });
            } else if !line.is_empty() {
                let s = active.get_or_insert_with(|| Segment {
                    text: String::new(),
                    speaker: None,
                    start: None,
                    end: None,
                    stamp: String::new(),
                });
                if !s.text.is_empty() {
                    s.text.push(' ');
                }
                s.text.push_str(line);
            } else if active
                .as_ref()
                .is_some_and(|s| s.start.is_none() && !s.text.is_empty())
            {
                result.push(active.take().unwrap());
            }
        }
        if let Some(s) = active {
            if !s.text.is_empty() {
                result.push(s);
            }
        }
        for i in 0..result.len().saturating_sub(1) {
            if let (Some(start), Some(end)) = (result[i].start, result[i + 1].start) {
                if end >= start {
                    result[i].end = Some(end);
                }
            }
        }
    }
    if result.is_empty() {
        return Err("No transcript speech could be read.".into());
    }
    if result.len() > 100_000 {
        return Err("Transcript has too many segments.".into());
    }
    Ok(result)
}
struct Candidate {
    path: PathBuf,
    content: String,
    hash: String,
    modified: DateTime<Utc>,
    source: Source,
}
fn scan(source: Source) -> Result<(Vec<Candidate>, usize), String> {
    let root = std::fs::canonicalize(&source.path)
        .map_err(|_| format!("{}: folder unavailable.", source.name))?;
    if !root.is_dir() {
        return Err(format!("{}: choose a folder.", source.name));
    }
    let mut pending = vec![(root.clone(), 0)];
    let mut files = vec![];
    let mut skipped = 0;
    let mut seen = 0;
    while let Some((dir, depth)) = pending.pop() {
        if depth > 12 {
            skipped += 1;
            continue;
        }
        for entry in std::fs::read_dir(dir)
            .map_err(|_| format!("{}: a folder could not be read.", source.name))?
        {
            let Ok(entry) = entry else {
                skipped += 1;
                continue;
            };
            seen += 1;
            if seen > 20_000 {
                return Err(format!(
                    "{}: source exceeds 20,000 entries; select a smaller folder.",
                    source.name
                ));
            }
            if entry.file_name().to_string_lossy().starts_with('.') {
                continue;
            }
            let Ok(kind) = entry.file_type() else {
                skipped += 1;
                continue;
            };
            if kind.is_symlink() {
                continue;
            }
            let path = entry.path();
            if kind.is_dir() {
                pending.push((path, depth + 1));
                continue;
            }
            if !kind.is_file() {
                continue;
            }
            let ext = path
                .extension()
                .and_then(|s| s.to_str())
                .unwrap_or("")
                .to_ascii_lowercase();
            if !["txt", "vtt", "srt"].contains(&ext.as_str()) {
                continue;
            }
            let name = entry.file_name().to_string_lossy().to_lowercase();
            if source.kind == "zoom"
                && ext == "txt"
                && !(name.contains("transcript")
                    || name.contains("closed_caption")
                    || name.ends_with("text.txt"))
            {
                continue;
            }
            let Ok(meta) = entry.metadata() else {
                skipped += 1;
                continue;
            };
            if meta.len() == 0
                || meta.len() > 10 * 1024 * 1024
                || meta.modified().ok().is_some_and(|t| {
                    SystemTime::now().duration_since(t).unwrap_or_default()
                        < Duration::from_secs(30)
                })
            {
                skipped += 1;
                continue;
            }
            // Canonical bounds also exclude Windows directory junctions escaping the source.
            let Ok(real) = path.canonicalize() else {
                skipped += 1;
                continue;
            };
            if !real.starts_with(&root) {
                continue;
            }
            let Ok(bytes) = std::fs::read(&real) else {
                skipped += 1;
                continue;
            };
            let content = if bytes.starts_with(&[0xff, 0xfe]) {
                String::from_utf16(
                    &bytes[2..]
                        .chunks_exact(2)
                        .map(|b| u16::from_le_bytes([b[0], b[1]]))
                        .collect::<Vec<_>>(),
                )
                .ok()
            } else {
                String::from_utf8(bytes.clone()).ok()
            };
            let Some(content) = content else {
                skipped += 1;
                continue;
            };
            files.push(Candidate {
                path: real,
                hash: hash(&bytes),
                content,
                modified: meta.modified().unwrap_or(SystemTime::now()).into(),
                source: source.clone(),
            });
        }
    }
    files.sort_by(|a, b| a.path.cmp(&b.path));
    Ok((files, skipped))
}

#[derive(Default, Serialize)]
pub struct SyncResult {
    imported: usize,
    existing: usize,
    changed: usize,
    skipped: usize,
    warnings: Vec<String>,
    groups: usize,
}
async fn import(pool: &SqlitePool, c: Candidate, managed: &Path) -> Result<&'static str, String> {
    let key = hash(c.path.to_string_lossy().as_bytes());
    let existing: Option<String> =
        sqlx::query_scalar("SELECT content_hash FROM source_imports WHERE path_key=?")
            .bind(&key)
            .fetch_optional(pool)
            .await
            .map_err(|_| "Cannot check source imports.")?;
    if let Some(prior) = existing {
        return Ok(if prior == c.hash {
            "existing"
        } else {
            "changed"
        });
    }
    let duplicate: Option<String> =
        sqlx::query_scalar("SELECT meeting_id FROM source_imports WHERE content_hash=? LIMIT 1")
            .bind(&c.hash)
            .fetch_optional(pool)
            .await
            .map_err(|_| "Cannot check duplicate transcripts.")?;
    let mut tx = pool
        .begin()
        .await
        .map_err(|_| "Cannot import transcript.")?;
    let now = Utc::now().to_rfc3339();
    let (meeting_id, status) = if let Some(id) = duplicate {
        (id, "existing")
    } else {
        let ext = c
            .path
            .extension()
            .and_then(|x| x.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        let segments = parse(&c.content, &ext)?;
        let id = format!("meeting-{}", uuid::Uuid::new_v4());
        let folder = managed.join(&id);
        std::fs::create_dir_all(&folder).map_err(|_| "Cannot create imported meeting folder.")?;
        let file_name = c
            .path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("Imported transcript");
        let parent = c
            .path
            .parent()
            .and_then(|p| p.file_name())
            .and_then(|p| p.to_str())
            .unwrap_or(file_name);
        let title = if file_name.contains("closed_caption")
            || file_name == "audio_transcript"
            || file_name == "transcript"
        {
            parent
        } else {
            file_name
        };
        let recorded_at = [parent, file_name]
            .into_iter()
            .find_map(|name| {
                let prefix = name.get(..19)?;
                let date = NaiveDateTime::parse_from_str(prefix, "%Y-%m-%d %H.%M.%S").ok()?;
                Local
                    .from_local_datetime(&date)
                    .earliest()
                    .map(|d| d.with_timezone(&Utc))
            })
            .unwrap_or(c.modified);
        sqlx::query(
            "INSERT INTO meetings(id,title,created_at,updated_at,folder_path) VALUES(?,?,?,?,?)",
        )
        .bind(&id)
        .bind(title)
        .bind(recorded_at.to_rfc3339())
        .bind(&now)
        .bind(folder.to_string_lossy().to_string())
        .execute(&mut *tx)
        .await
        .map_err(|_| "Cannot save imported meeting.")?;
        for s in segments {
            sqlx::query("INSERT INTO transcripts(id,meeting_id,transcript,timestamp,audio_start_time,audio_end_time,duration,speaker) VALUES(?,?,?,?,?,?,?,?)").bind(format!("transcript-{}",uuid::Uuid::new_v4())).bind(&id).bind(s.text).bind(s.stamp).bind(s.start).bind(s.end).bind(s.end.zip(s.start).map(|(e,b)|e-b)).bind(s.speaker).execute(&mut *tx).await.map_err(|_|"Cannot save imported transcript segments.")?;
        }
        std::fs::write(folder.join("source.json"),serde_json::to_vec_pretty(&serde_json::json!({"source":c.source.name,"path":c.path,"imported_at":now,"original_preserved":true})).map_err(|_|"Cannot save source reference.")?).map_err(|_|"Cannot save source reference.")?;
        (id, "imported")
    };
    sqlx::query("INSERT INTO source_imports VALUES(?,?,?,?,?)")
        .bind(key)
        .bind(c.source.id)
        .bind(c.hash)
        .bind(meeting_id)
        .bind(now)
        .execute(&mut *tx)
        .await
        .map_err(|_| "Cannot save import identity.")?;
    tx.commit()
        .await
        .map_err(|_| "Cannot finish transcript import.")?;
    Ok(status)
}

fn words(text: &str) -> HashMap<String, f64> {
    const STOP:&str="a an and are as at be been being but by can could did do does for from had has have he her here him his how i if in into is it its just know like may me meeting meetings my no not of on one or our out really recording said say she should so some than that the their them then there these they thing think this those to transcript um up us very was we well were what when where which who why will with would yeah yes you your zoom also about actually going okay right time want need people got go get now";
    let stop: HashSet<_> = STOP.split_whitespace().collect();
    let mut counts = HashMap::new();
    for word in text.split(|c: char| !c.is_alphanumeric() && c != '-') {
        let w = word.to_lowercase();
        if w.chars().count() >= 3
            && w.len() <= 50
            && !stop.contains(w.as_str())
            && w.chars().any(char::is_alphabetic)
        {
            *counts.entry(w).or_insert(0.0) += 1.0;
        }
    }
    counts
}
fn vectors(documents: &[String]) -> Vec<HashMap<String, f64>> {
    let raw: Vec<_> = documents.iter().map(|t| words(t)).collect();
    let mut df = HashMap::new();
    for row in &raw {
        for key in row.keys() {
            *df.entry(key.clone()).or_insert(0usize) += 1;
        }
    }
    raw.into_iter()
        .map(|row| {
            let mut v: HashMap<_, _> = row
                .into_iter()
                .map(|(k, n)| {
                    let weight = (1.0 + n.ln())
                        * (1.0 + ((documents.len() as f64 + 1.0) / (df[&k] as f64 + 1.0)).ln());
                    (k, weight)
                })
                .collect();
            let norm = v.values().map(|x| x * x).sum::<f64>().sqrt();
            if norm > 0.0 {
                for n in v.values_mut() {
                    *n /= norm;
                }
            }
            v
        })
        .collect()
}
fn similarity(a: &HashMap<String, f64>, b: &HashMap<String, f64>) -> f64 {
    a.iter().map(|(k, v)| v * b.get(k).unwrap_or(&0.0)).sum()
}
fn clusters(documents: &[String], threshold: f64) -> Vec<Vec<usize>> {
    let v = vectors(documents);
    let mut groups: Vec<Vec<usize>> = vec![];
    for i in 0..v.len() {
        // Complete-link compatibility prevents chains of weak overlaps merging
        // unrelated projects through a single broad meeting.
        let best = groups
            .iter()
            .enumerate()
            .filter_map(|(g, members)| {
                let score = members
                    .iter()
                    .map(|j| similarity(&v[i], &v[*j]))
                    .fold(1.0, f64::min);
                let shared = members.iter().all(|j| {
                    v[i].keys()
                        .filter(|k| v[*j].contains_key(*k))
                        .take(2)
                        .count()
                        >= 2
                });
                if score >= threshold && shared {
                    Some((g, score))
                } else {
                    None
                }
            })
            .max_by(|a, b| a.1.total_cmp(&b.1));
        if let Some((g, _)) = best {
            groups[g].push(i);
        } else {
            groups.push(vec![i]);
        }
    }
    groups
}
#[derive(Serialize, sqlx::FromRow)]
pub struct GroupMembership {
    pub meeting_id: String,
    pub group_id: String,
    pub label: String,
}
async fn regroup(pool: &SqlitePool, threshold: f64) -> Result<usize, String> {
    let rows:Vec<(String,String,String)>=sqlx::query_as("SELECT m.id,m.title,COALESCE((SELECT substr(group_concat(transcript,' '),1,10000) FROM (SELECT transcript FROM transcripts WHERE meeting_id=m.id ORDER BY rowid LIMIT 80)),'') FROM meetings m ORDER BY m.created_at,m.id").fetch_all(pool).await.map_err(|_|"Cannot read meetings for grouping.")?;
    let docs: Vec<_> = rows
        .iter()
        .map(|(_, title, text)| format!("{title} {title} {title} {text}"))
        .collect();
    let groups = tauri::async_runtime::spawn_blocking(move || clusters(&docs, threshold))
        .await
        .map_err(|_| "Topic grouping failed.")?;
    let mut tx = pool
        .begin()
        .await
        .map_err(|_| "Cannot save conversation folders.")?;
    sqlx::query("DELETE FROM conversation_groups")
        .execute(&mut *tx)
        .await
        .map_err(|_| "Cannot refresh conversation folders.")?;
    let mut count = 0;
    for group in groups.into_iter().filter(|g| g.len() > 1) {
        count += 1;
        let anchor = &rows[group[0]];
        let group_id = format!("topic-{}", hash(anchor.0.as_bytes())[..16].to_string());
        // An actual meeting title is clearer than generated keyword fragments.
        let label = anchor.1.chars().take(90).collect::<String>();
        for i in group {
            sqlx::query("INSERT INTO conversation_groups VALUES(?,?,?)")
                .bind(&rows[i].0)
                .bind(&group_id)
                .bind(&label)
                .execute(&mut *tx)
                .await
                .map_err(|_| "Cannot save conversation folder.")?;
        }
    }
    tx.commit()
        .await
        .map_err(|_| "Cannot finish topic grouping.")?;
    Ok(count)
}
#[tauri::command]
pub async fn conversation_groups(
    app: AppHandle,
    state: tauri::State<'_, AppState>,
) -> Result<Vec<GroupMembership>, String> {
    if !load(&app)?.grouping_enabled {
        return Ok(vec![]);
    }
    schema(state.db_manager.pool()).await?;
    sqlx::query_as(
        "SELECT meeting_id,group_id,label FROM conversation_groups ORDER BY label,meeting_id",
    )
    .fetch_all(state.db_manager.pool())
    .await
    .map_err(|_| "Cannot load conversation folders.".into())
}
#[tauri::command]
pub async fn sync_transcript_sources(
    app: AppHandle,
    state: tauri::State<'_, AppState>,
    group_only: Option<bool>,
) -> Result<SyncResult, String> {
    let _guard = SYNC
        .try_lock()
        .map_err(|_| "Transcript source sync is already running.")?;
    if crate::audio::recording_commands::is_recording().await {
        return Err("Source sync is paused while recording.".into());
    }
    let config = load(&app)?;
    let pool = state.db_manager.pool();
    schema(pool).await?;
    let mut report = SyncResult::default();
    let managed = app
        .path()
        .app_data_dir()
        .map_err(|_| "Cannot locate imported transcripts.")?
        .join("imported-transcripts");
    if !group_only.unwrap_or(false) {
        for source in config.sources.into_iter().filter(|s| s.enabled) {
            let result = tauri::async_runtime::spawn_blocking(move || scan(source))
                .await
                .map_err(|_| "Transcript folder scan failed.")?;
            match result {
                Err(e) => report.warnings.push(e),
                Ok((files, skipped)) => {
                    report.skipped += skipped;
                    for candidate in files {
                        match import(pool, candidate, &managed).await {
                            Ok("imported") => report.imported += 1,
                            Ok("changed") => report.changed += 1,
                            Ok(_) => report.existing += 1,
                            Err(_) => report.skipped += 1,
                        }
                    }
                }
            }
        }
    }
    if config.grouping_enabled {
        report.groups = regroup(pool, config.grouping_threshold).await?;
    }
    let _ = app.emit("transcript-sources-synced", &report);
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn zoom_speakers_multiline_and_midnight_are_preserved() {
        let v=parse("[Researcher A] 23:59:58\nControl group has 12 samples.\nUse blinded scoring.\n\n[Researcher B] 00:00:03\nWe have not approved a dose increase.","txt").unwrap();
        assert_eq!(v.len(), 2);
        assert_eq!(v[0].speaker.as_deref(), Some("Researcher A"));
        assert!(v[0].text.contains("12 samples. Use blinded"));
        assert_eq!(v[1].start, Some(5.0));
        assert!(v[1].text.contains("not approved"));
    }
    #[test]
    fn timed_captions_and_plain_text_keep_content() {
        let v=parse("WEBVTT\n\n1\n00:00:01.000 --> 00:00:03.500\n<v Alex>Protein R1 binds B2.</v>\n\n2\n00:00:04.000 --> 00:00:06.000\nMaya: This is preliminary.","vtt").unwrap();
        assert_eq!(v.len(), 2);
        assert_eq!(v[0].speaker.as_deref(), Some("Alex"));
        assert_eq!(v[0].end, Some(3.5));
        assert_eq!(v[1].text, "This is preliminary.");
        assert_eq!(
            parse("1\n00:00:02,300 --> 00:00:04,100\nDose is 40 nM.", "srt").unwrap()[0].start,
            Some(2.3)
        );
        assert_eq!(
            parse("First paragraph.\n\nSecond paragraph.", "txt")
                .unwrap()
                .len(),
            2
        );
        assert!(parse("WEBVTT\n\nNOTE metadata only", "vtt").is_err());
    }
    #[test]
    fn related_projects_group_without_single_link_chaining() {
        let docs = vec![
            "Receptor protein R1 structural binding assay peptide ligand validation".into(),
            "R1 receptor protein binding peptide assay validation experiment".into(),
            "Ornamental seed irradiation germination mutation breeding plants".into(),
            "Seed plants germination ornamental irradiation mutation breeding".into(),
        ];
        let g = clusters(&docs, 0.20);
        assert_eq!(g.len(), 2);
        assert_eq!(g[0], vec![0, 1]);
        assert_eq!(g[1], vec![2, 3]);
        let docs = vec![
            "protein receptor ligand".into(),
            "protein receptor ligand seed plant growth".into(),
            "seed plant growth".into(),
        ];
        assert_eq!(clusters(&docs, 0.15).len(), 2);
    }
    #[tokio::test]
    async fn importing_is_atomic_deduplicated_and_preserves_existing_notes() {
        let pool = SqlitePool::connect("sqlite::memory:").await.unwrap();
        sqlx::query("CREATE TABLE meetings(id TEXT PRIMARY KEY,title TEXT,created_at TEXT,updated_at TEXT,folder_path TEXT)").execute(&pool).await.unwrap();
        sqlx::query("CREATE TABLE transcripts(id TEXT PRIMARY KEY,meeting_id TEXT,transcript TEXT,timestamp TEXT,audio_start_time REAL,audio_end_time REAL,duration REAL,speaker TEXT)").execute(&pool).await.unwrap();
        schema(&pool).await.unwrap();
        let root = tempfile::tempdir().unwrap();
        let c = |path: &str, text: &str| Candidate {
            path: root.path().join(path),
            hash: hash(text.as_bytes()),
            content: text.into(),
            modified: Utc::now(),
            source: Source {
                id: "custom".into(),
                name: "Test".into(),
                path: root.path().to_string_lossy().into(),
                enabled: true,
                kind: "custom".into(),
            },
        };
        assert_eq!(
            import(
                &pool,
                c("one.txt", "Important source evidence."),
                root.path()
            )
            .await
            .unwrap(),
            "imported"
        );
        assert_eq!(
            import(
                &pool,
                c("one.txt", "Important source evidence."),
                root.path()
            )
            .await
            .unwrap(),
            "existing"
        );
        assert_eq!(
            import(
                &pool,
                c("copy.txt", "Important source evidence."),
                root.path()
            )
            .await
            .unwrap(),
            "existing"
        );
        assert_eq!(
            import(&pool, c("one.txt", "Changed evidence."), root.path())
                .await
                .unwrap(),
            "changed"
        );
        let count: i64 = sqlx::query_scalar("SELECT count(*) FROM meetings")
            .fetch_one(&pool)
            .await
            .unwrap();
        assert_eq!(count, 1);
        let text: String = sqlx::query_scalar("SELECT transcript FROM transcripts")
            .fetch_one(&pool)
            .await
            .unwrap();
        assert_eq!(text, "Important source evidence.");
        assert_eq!(regroup(&pool,0.20).await.unwrap(),0);
    }
}
