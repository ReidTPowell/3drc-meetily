//! Sample a local video on its playback timeline and retain settled changes.
use super::*;
use crate::audio::media_import::{command, Process};
use anyhow::{anyhow, Result};
use std::{io::Read, process::Stdio, sync::mpsc, time::Duration};

pub fn extract(
    ffmpeg: &Path,
    source: &Path,
    folder: &Path,
    duration: f64,
    cancel: &AtomicBool,
    progress: impl Fn(u32),
) -> Result<usize> {
    let mut child = Process(
        command(ffmpeg)
            .args([
                "-loglevel",
                "error",
                "-threads",
                "2",
                "-protocol_whitelist",
                "file,pipe",
                "-copyts",
                "-start_at_zero",
                "-i",
            ])
            .arg(source)
            .args([
                "-map",
                "0:V:0",
                "-an",
                "-sn",
                "-dn",
                "-vf",
                "fps=2:start_time=0,scale=96:54:flags=area",
                "-pix_fmt",
                "rgb24",
                "-f",
                "rawvideo",
                "pipe:1",
            ])
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()?,
    );
    let mut stdout = child
        .0
        .stdout
        .take()
        .ok_or_else(|| anyhow!("Could not read video frames."))?;
    let (sender, receiver) = mpsc::sync_channel(2);
    let reader = std::thread::spawn(move || loop {
        let mut frame = vec![0u8; 96 * 54 * 3];
        match stdout.read_exact(&mut frame) {
            Ok(()) => {
                if sender.send(Ok(frame)).is_err() {
                    break;
                }
            }
            Err(error) => {
                if error.kind() != std::io::ErrorKind::UnexpectedEof {
                    let _ = sender.send(Err(error));
                }
                break;
            }
        }
    });
    let mut detector = detector::ChangeDetector::default();
    let mut timestamps = Vec::new();
    let scan = (|| -> Result<()> {
        let mut index = 0u64;
        let mut last_progress = 0;
        loop {
            if cancel.load(Ordering::SeqCst) {
                return Err(anyhow!("Import cancelled"));
            }
            match receiver.recv_timeout(Duration::from_millis(100)) {
                Ok(Ok(frame)) => {
                    let timestamp = index as f64 * 0.5;
                    if detector.observe(&frame, index * 500) {
                        timestamps.push(timestamp);
                    }
                    index += 1;
                    let percent = ((timestamp / duration * 70.0) as u32).min(70);
                    if percent > last_progress {
                        progress(percent);
                        last_progress = percent;
                    }
                }
                Ok(Err(_)) => return Err(anyhow!("Could not read the video recording.")),
                Err(mpsc::RecvTimeoutError::Timeout) => continue,
                Err(mpsc::RecvTimeoutError::Disconnected) => break,
            }
        }
        if !child.wait(cancel, None)?.success() {
            return Err(anyhow!(
                "Video decoding failed. Check the recording's codec and file integrity."
            ));
        }
        if timestamps.is_empty() {
            return Err(anyhow!("No readable video frames were found."));
        }
        Ok(())
    })();
    // Close the channel before joining, so a blocked reader can exit on cancellation.
    drop(receiver);
    drop(child);
    reader
        .join()
        .map_err(|_| anyhow!("Video frame reader failed."))?;
    scan?;

    let dir = screenshot_dir(folder).map_err(|e| anyhow!(e))?;
    std::fs::create_dir(&dir)?;
    let mut manifest = Manifest {
        version: 1,
        screenshots: vec![],
    };
    for (index, &timestamp) in timestamps.iter().enumerate() {
        if cancel.load(Ordering::SeqCst) {
            return Err(anyhow!("Import cancelled"));
        }
        let id = uuid::Uuid::new_v4().to_string();
        let filename = format!("{id}.png");
        let output = dir.join(&filename);
        let mut process = Process(
            command(ffmpeg)
                .args([
                    "-loglevel",
                    "error",
                    "-threads",
                    "2",
                    "-protocol_whitelist",
                    "file,pipe",
                    "-ss",
                ])
                .arg(format!("{timestamp:.3}"))
                .arg("-i")
                .arg(source)
                .args([
                    "-map",
                    "0:V:0",
                    "-an",
                    "-sn",
                    "-dn",
                    "-frames:v",
                    "1",
                    "-vf",
                    "scale='min(2560,iw)':-2",
                    "-update",
                    "1",
                    "-y",
                ])
                .arg(&output)
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()?,
        );
        if !process.wait(cancel, None)?.success() {
            return Err(anyhow!(
                "Could not save a video screenshot. Check the recording and available disk space."
            ));
        }
        let (width, height) = image::image_dimensions(&output)?;
        manifest.screenshots.push(Shot {
            id,
            filename,
            timestamp,
            width,
            height,
        });
        {
            let _guard = FILES.lock().unwrap();
            write_manifest(&dir, &manifest).map_err(|e| anyhow!(e))?;
        }
        progress(70 + ((index + 1) * 30 / timestamps.len()) as u32);
    }
    Ok(manifest.screenshots.len())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "requires the synthetic two-slide MP4 fixture and bundled FFmpeg"]
    fn synthetic_video_frames_and_cancellation() {
        let source = PathBuf::from(std::env::var("MEETILY_TEST_VIDEO").unwrap());
        let ffmpeg = crate::audio::media_import::ffmpeg().unwrap();
        let folder = tempfile::tempdir().unwrap();
        let cancel = AtomicBool::new(false);
        let count = extract(&ffmpeg, &source, folder.path(), 24.0, &cancel, |_| {}).unwrap();
        assert_eq!(
            count, 2,
            "Only the initial slide and settled change should be saved"
        );
        let manifest = read_manifest(&folder.path().join("screenshots")).unwrap();
        assert_eq!(manifest.screenshots[0].timestamp, 0.0);
        assert!((manifest.screenshots[1].timestamp - 13.0).abs() <= 0.5);
        for shot in manifest.screenshots {
            assert!(shot.width >= 1000 && shot.height >= 300);
        }
        let cancelled_folder = tempfile::tempdir().unwrap();
        let began = std::time::Instant::now();
        let result = extract(
            &ffmpeg,
            &source,
            cancelled_folder.path(),
            24.0,
            &cancel,
            |_| {
                cancel.store(true, Ordering::SeqCst);
            },
        );
        assert!(result.unwrap_err().to_string().contains("cancelled"));
        assert!(began.elapsed() < Duration::from_secs(5));
    }
}
