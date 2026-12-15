//! Local, cancellable FFmpeg operations for retrospective video import.
use anyhow::{anyhow, Result};
use std::{
    io::Read,
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::atomic::{AtomicBool, Ordering},
    time::{Duration, Instant},
};

#[derive(Debug)]
pub struct MediaInfo {
    pub duration: f64,
    pub has_video: bool,
}

pub fn ffmpeg() -> Result<PathBuf> {
    super::ffmpeg::find_ffmpeg_path().ok_or_else(|| anyhow!("FFmpeg is required to import video."))
}

pub fn local_command(exe: &Path) -> Command {
    let mut command = Command::new(exe);
    command.stdin(Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x08000000);
    }
    command
}

pub fn command(exe: &Path) -> Command {
    let mut command = local_command(exe);
    command.args(["-nostdin", "-hide_banner"]);
    command
}

// Always reap the child, including on cancellation, read errors and unwinding.
pub struct Process(pub Child);
impl Drop for Process {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}
impl Process {
    pub fn wait(
        &mut self,
        cancel: &AtomicBool,
        timeout: Option<Duration>,
    ) -> Result<std::process::ExitStatus> {
        let started = Instant::now();
        loop {
            if cancel.load(Ordering::SeqCst) {
                return Err(anyhow!("Import cancelled"));
            }
            if timeout.is_some_and(|limit| started.elapsed() > limit) {
                return Err(anyhow!("The media operation timed out."));
            }
            if let Some(status) = self.0.try_wait()? {
                return Ok(status);
            }
            std::thread::sleep(Duration::from_millis(100));
        }
    }
}

pub fn parse_metadata(text: &str) -> Result<MediaInfo> {
    let has_audio = text
        .lines()
        .any(|line| line.contains("Stream #") && line.contains("Audio:"));
    if !has_audio {
        return Err(anyhow!(
            "No audio track was found. Choose a recording containing meeting audio."
        ));
    }
    let has_video = text.lines().any(|line| {
        line.contains("Stream #") && line.contains("Video:") && !line.contains("attached pic")
    });
    let pattern = regex::Regex::new(r"Duration: (\d+):(\d+):(\d+(?:\.\d+)?)").unwrap();
    let captures = pattern
        .captures(text)
        .ok_or_else(|| anyhow!("This recording has no readable duration."))?;
    let duration = captures[1].parse::<f64>()? * 3600.0
        + captures[2].parse::<f64>()? * 60.0
        + captures[3].parse::<f64>()?;
    if !duration.is_finite() || duration <= 0.0 {
        return Err(anyhow!(
            "This recording is empty or has an invalid duration."
        ));
    }
    Ok(MediaInfo {
        duration,
        has_video,
    })
}

pub fn probe(exe: &Path, source: &Path, cancel: &AtomicBool) -> Result<MediaInfo> {
    let output = tempfile::tempfile()?;
    let mut process = Process(
        command(exe)
            .args(["-protocol_whitelist", "file,pipe", "-i"])
            .arg(source)
            .stdout(Stdio::null())
            .stderr(output.try_clone()?)
            .spawn()?,
    );
    // ffmpeg -i exits nonzero when no output is requested; metadata is still valid.
    process.wait(cancel, Some(Duration::from_secs(30)))?;
    use std::io::{Seek, SeekFrom};
    let mut output = output;
    output.seek(SeekFrom::Start(0))?;
    let mut text = String::new();
    output.take(128 * 1024).read_to_string(&mut text)?;
    parse_metadata(&text)
}

pub fn extract_audio(exe: &Path, source: &Path, output: &Path, cancel: &AtomicBool) -> Result<()> {
    let mut process = Process(
        command(exe)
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
                "0:a:0",
                "-vn",
                "-sn",
                "-dn",
                "-af",
                "aresample=16000:async=1:first_pts=0",
                "-ac",
                "1",
                "-ar",
                "16000",
                "-c:a",
                "pcm_s16le",
                "-rf64",
                "auto",
                "-y",
            ])
            .arg(output)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()?,
    );
    if !process.wait(cancel, None)?.success() {
        return Err(anyhow!("Could not extract the video's audio. The codec may be unsupported or the recording damaged."));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "requires synthetic MP4 and bundled FFmpeg"]
    fn synthetic_streams_and_audio_timeline() {
        let ffmpeg = ffmpeg().unwrap();
        let source = PathBuf::from(std::env::var("MEETILY_TEST_VIDEO").unwrap());
        let folder = tempfile::tempdir().unwrap();
        let cancel = AtomicBool::new(false);
        let remux = |output: &Path, arguments: &[&str]| {
            let mut process = Process(
                command(&ffmpeg)
                    .args(["-loglevel", "error", "-i"])
                    .arg(&source)
                    .args(arguments)
                    .arg("-y")
                    .arg(output)
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .spawn()
                    .unwrap(),
            );
            assert!(process
                .wait(&cancel, Some(Duration::from_secs(20)))
                .unwrap()
                .success());
        };
        let audio_only = folder.path().join("audio-only.mp4");
        remux(&audio_only, &["-map", "0:a:0", "-c:a", "copy"]);
        assert!(!probe(&ffmpeg, &audio_only, &cancel).unwrap().has_video);
        let silent = folder.path().join("no-audio.mp4");
        remux(&silent, &["-map", "0:V:0", "-c:v", "copy", "-an"]);
        assert!(probe(&ffmpeg, &silent, &cancel)
            .unwrap_err()
            .to_string()
            .contains("No audio"));
        let mov = folder.path().join("slides.mov");
        remux(&mov, &["-c", "copy"]);
        assert!(probe(&ffmpeg, &mov, &cancel).unwrap().has_video);
        let delayed = folder.path().join("delayed.mp4");
        let mut process = Process(
            command(&ffmpeg)
                .args(["-loglevel", "error", "-i"])
                .arg(&source)
                .args(["-itsoffset", "2", "-i"])
                .arg(&source)
                .args([
                    "-map", "0:V:0", "-map", "1:a:0", "-c", "copy", "-t", "24", "-y",
                ])
                .arg(&delayed)
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
                .unwrap(),
        );
        assert!(process
            .wait(&cancel, Some(Duration::from_secs(20)))
            .unwrap()
            .success());
        let wav = folder.path().join("aligned.wav");
        extract_audio(&ffmpeg, &delayed, &wav, &cancel).unwrap();
        let decoded = crate::audio::decoder::decode_audio_file(&wav)
            .unwrap()
            .to_whisper_format();
        assert!(
            decoded[..16000].iter().all(|sample| sample.abs() < 0.001),
            "Audio offsets must be padded, not shifted onto slide zero"
        );
        assert!(decoded[32000..80000]
            .iter()
            .any(|sample| sample.abs() > 0.05));
    }
    #[test]
    fn parses_media_streams_and_ignores_cover_art() {
        let info = parse_metadata(
            "Duration: 01:02:03.50\n Stream #0:0: Video: h264\n Stream #0:1: Audio: aac",
        )
        .unwrap();
        assert_eq!(info.duration, 3723.5);
        assert!(info.has_video);
        assert!(!parse_metadata("Duration: 00:01:00.00\n Stream #0:0: Video: png (attached pic)\n Stream #0:1: Audio: aac").unwrap().has_video);
        assert!(
            parse_metadata("Duration: 00:01:00.00\n Stream #0:0: Video: h264")
                .unwrap_err()
                .to_string()
                .contains("No audio")
        );
        assert!(parse_metadata("Duration: N/A\n Stream #0:0: Audio: aac").is_err());
    }
}
