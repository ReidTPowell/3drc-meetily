use super::*;
use image::{imageops::FilterType, DynamicImage, ImageFormat, RgbaImage};
use std::{io::Cursor, time::Duration};
use xcap::{Monitor, Window};

pub fn sources() -> Result<Vec<Source>, String> {
    let mut sources: Vec<_> = Window::all()
        .map_err(|_| "Cannot enumerate windows.")?
        .into_iter()
        .filter_map(|window| {
            let process_id = window.pid().ok()?;
            let title = window.title().ok()?;
            if process_id == std::process::id()
                || title.trim().is_empty()
                || window.is_minimized().unwrap_or(true)
            {
                return None;
            }
            Some(Source {
                target: CaptureTarget::Window {
                    window_id: window.id().ok()?,
                    process_id,
                },
                title,
                app: window.app_name().unwrap_or_default(),
            })
        })
        .collect();
    sources.sort_by_key(|s| {
        (
            !s.app.to_lowercase().contains("zoom"),
            s.title.to_lowercase(),
        )
    });
    for (index, monitor) in Monitor::all()
        .map_err(|_| "Cannot enumerate monitors.")?
        .into_iter()
        .enumerate()
    {
        let (Ok(monitor_id), Ok(width), Ok(height)) =
            (monitor.id(), monitor.width(), monitor.height())
        else {
            continue;
        };
        sources.push(Source {
            target: CaptureTarget::Monitor { monitor_id },
            title: format!(
                "Display {} ? {} ? {} ? {}{}",
                index + 1,
                monitor.friendly_name().unwrap_or_else(|_| "Monitor".into()),
                width,
                height,
                if monitor.is_primary().unwrap_or(false) {
                    " (primary)"
                } else {
                    ""
                }
            ),
            app: "Display".into(),
        });
    }
    Ok(sources)
}

enum SelectedSource {
    Window(Window),
    Monitor(Monitor),
}

fn selected_source(selection: &Selection) -> Result<SelectedSource, String> {
    if let Some(region) = &selection.region {
        region.validate()?;
    }
    match selection.target {
        CaptureTarget::Window {
            window_id,
            process_id,
        } => {
            if process_id == std::process::id() {
                return Err("Select the meeting window, not Meetily.".into());
            }
            let window = Window::all().map_err(|_| "Cannot enumerate windows.")?.into_iter()
                .find(|w| w.id().ok() == Some(window_id) && w.pid().ok() == Some(process_id))
                .ok_or("The selected window is closed or unavailable. Select it again before your next recording.")?;
            if window.is_minimized().unwrap_or(true) {
                return Err("Restore the selected window before recording.".into());
            }
            Ok(SelectedSource::Window(window))
        }
        CaptureTarget::Monitor { monitor_id } => {
            let monitor = Monitor::all()
                .map_err(|_| "Cannot enumerate monitors.")?
                .into_iter()
                .find(|m| m.id().ok() == Some(monitor_id))
                .ok_or("The selected monitor is disconnected or unavailable.")?;
            Ok(SelectedSource::Monitor(monitor))
        }
    }
}

pub fn validate(selection: &Selection) -> Result<(), String> {
    selected_source(selection).map(|_| ())
}

fn capture(source: &SelectedSource, selection: &Selection) -> Result<RgbaImage, String> {
    let image = match (source, &selection.target) {
        (SelectedSource::Window(window), CaptureTarget::Window { process_id, .. }) => {
            if window.pid().ok() != Some(*process_id) || window.is_minimized().unwrap_or(true) {
                return Err("The selected window is closed, minimized, or unavailable.".into());
            }
            window.capture_image().map_err(|_| {
                "Cannot capture the selected window. Restore it and select it again."
            })?
        }
        (SelectedSource::Monitor(monitor), CaptureTarget::Monitor { monitor_id }) => {
            // Disconnection is an error, never an instruction to capture a different display.
            if !Monitor::all()
                .map_err(|_| "Cannot check the selected monitor.")?
                .iter()
                .any(|m| m.id().ok() == Some(*monitor_id))
            {
                return Err("The selected monitor was disconnected. Select it again before your next recording.".into());
            }
            monitor
                .capture_image()
                .map_err(|_| "Cannot capture the selected monitor.")?
        }
        _ => return Err("The capture source changed unexpectedly.".into()),
    };
    if image.width() < 16 || image.height() < 16 {
        return Err("The selected capture source is too small.".into());
    }
    crop(image, selection.region.as_ref())
}

fn crop(image: RgbaImage, region: Option<&Region>) -> Result<RgbaImage, String> {
    let image = if let Some(region) = region {
        region.validate()?;
        let x = (region.x * image.width() as f64).floor() as u32;
        let y = (region.y * image.height() as f64).floor() as u32;
        let width = ((region.width * image.width() as f64).floor() as u32)
            .max(1)
            .min(image.width() - x);
        let height = ((region.height * image.height() as f64).floor() as u32)
            .max(1)
            .min(image.height() - y);
        image::imageops::crop_imm(&image, x, y, width, height).to_image()
    } else {
        image
    };
    Ok(image)
}

fn data_url(image: DynamicImage) -> Result<String, String> {
    let mut png = Cursor::new(Vec::new());
    image
        .write_to(&mut png, ImageFormat::Png)
        .map_err(|_| "Cannot encode screenshot.")?;
    Ok(format!(
        "data:image/png;base64,{}",
        STANDARD.encode(png.into_inner())
    ))
}

pub fn preview(selection: &Selection) -> Result<String, String> {
    let source = selected_source(selection)?;
    let image = capture(&source, selection)?;
    data_url(DynamicImage::ImageRgba8(image).thumbnail(1280, 800))
}

pub fn read_image(path: &Path, thumbnail: bool) -> Result<String, String> {
    if std::fs::metadata(path)
        .map_err(|_| "Screenshot file is missing.")?
        .len()
        > 32 * 1024 * 1024
    {
        return Err("Screenshot is too large to display.".into());
    }
    let image = image::open(path).map_err(|_| "Cannot decode screenshot.")?;
    data_url(if thumbnail {
        image.thumbnail(360, 240)
    } else {
        image
    })
}

pub fn run<R: Runtime>(
    app: &AppHandle<R>,
    selection: &Selection,
    folder: &Path,
    state: &Arc<RecordingState>,
    cancel: &AtomicBool,
) -> Result<(), String> {
    validate(selection)?;
    let source = selected_source(selection)?;
    let dir = screenshot_dir(folder)?;
    if dir.exists() {
        // A recording folder may be reused for the same title/minute. Never mix sessions.
        return Err(
            "This recording folder already contains screenshots. Use a distinct meeting name."
                .into(),
        );
    }
    std::fs::create_dir(&dir)
        .map_err(|_| "Cannot create the screenshot folder (check disk space).")?;
    let mut manifest = Manifest {
        version: 1,
        screenshots: vec![],
    };
    {
        let _guard = FILES.lock().unwrap();
        write_manifest(&dir, &manifest)?;
    }
    let mut detector = detector::ChangeDetector::default();
    while !cancel.load(Ordering::SeqCst) && state.is_recording() {
        if state.is_active() {
            // Windows transcript chunk timestamps use recording duration (including pauses).
            // Use that same clock for links, and the active clock only for screenshot cooldown.
            let timestamp = state.get_recording_duration().unwrap_or(0.0);
            let active_ms = (state.get_active_recording_duration().unwrap_or(0.0) * 1000.0) as u64;
            let image = capture(&source, selection)?;
            let fingerprint = image::imageops::resize(&image, 96, 54, FilterType::Triangle);
            let fingerprint = DynamicImage::ImageRgba8(fingerprint).to_rgb8().into_raw();
            if detector.observe(&fingerprint, active_ms)
                && !cancel.load(Ordering::SeqCst)
                && state.is_active()
            {
                let _guard = FILES.lock().unwrap();
                if cancel.load(Ordering::SeqCst) || !state.is_active() {
                    continue;
                }
                let id = uuid::Uuid::new_v4().to_string();
                let filename = format!("{id}.png");
                image
                    .save_with_format(dir.join(&filename), ImageFormat::Png)
                    .map_err(|_| "Cannot save screenshots (check disk space).")?;
                manifest.screenshots.push(Shot {
                    id,
                    filename,
                    timestamp,
                    width: image.width(),
                    height: image.height(),
                });
                if let Err(error) = write_manifest(&dir, &manifest) {
                    if let Some(shot) = manifest.screenshots.pop() {
                        let _ = std::fs::remove_file(dir.join(shot.filename));
                    }
                    return Err(error);
                }
                status(app, |s| s.count = manifest.screenshots.len());
            }
        }
        // Interruptible sampling interval; no sleep on the audio or UI thread.
        for _ in 0..10 {
            if cancel.load(Ordering::SeqCst) || !state.is_recording() {
                return Ok(());
            }
            std::thread::sleep(Duration::from_millis(50));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn monitor_sources_validate_without_capturing_the_desktop() {
        let monitors: Vec<_> = sources()
            .unwrap()
            .into_iter()
            .filter(|s| matches!(s.target, CaptureTarget::Monitor { .. }))
            .collect();
        for monitor in monitors {
            validate(&Selection {
                target: monitor.target,
                region: None,
            })
            .unwrap();
        }
    }

    #[test]
    fn window_and_monitor_use_the_same_normalized_crop() {
        let image = RgbaImage::from_pixel(100, 80, image::Rgba([100, 150, 200, 255]));
        let region = Region {
            x: 0.1,
            y: 0.25,
            width: 0.5,
            height: 0.5,
        };
        let result = crop(image, Some(&region)).unwrap();
        assert_eq!(result.dimensions(), (50, 40));
        assert_eq!(*result.get_pixel(0, 0), image::Rgba([100, 150, 200, 255]));
    }

    /// Opt-in synthetic-window test. It never opens a microphone or captures Zoom.
    #[test]
    #[ignore = "requires the synthetic ScreenshotFixture window and control file"]
    fn captures_fixture_with_pause_cooldown_and_stop() {
        let title =
            std::env::var("MEETILY_FIXTURE_TITLE").expect("Set the synthetic fixture title");
        assert!(title.starts_with("Meetily screenshot fixture "));
        let control = PathBuf::from(
            std::env::var("MEETILY_FIXTURE_CONTROL").expect("Set fixture control file"),
        );
        let source = sources()
            .unwrap()
            .into_iter()
            .find(|s| s.title == title && matches!(s.target, CaptureTarget::Window { .. }))
            .expect("Synthetic fixture window must be open");
        let selection = Selection {
            target: source.target,
            region: Some(Region {
                x: 0.05,
                y: 0.05,
                width: 0.9,
                height: 0.9,
            }),
        };
        let preview = preview(&selection).unwrap();
        assert!(preview.starts_with("data:image/png;base64,"));
        let mut invalid = selection.clone();
        if let CaptureTarget::Window { process_id, .. } = &mut invalid.target {
            *process_id = 0;
        }
        assert!(validate(&invalid).is_err());

        let app = tauri::test::mock_builder()
            .build(tauri::test::mock_context(tauri::test::noop_assets()))
            .unwrap();
        let handle = app.handle().clone();
        let folder = tempfile::tempdir().unwrap();
        let dir = folder.path().join("screenshots");
        let output = folder.path().to_path_buf();
        let state = RecordingState::new();
        state.start_recording().unwrap();
        let cancel = Arc::new(AtomicBool::new(false));
        let thread_state = state.clone();
        let thread_cancel = cancel.clone();
        let thread = std::thread::spawn(move || {
            run(&handle, &selection, &output, &thread_state, &thread_cancel)
        });
        let wait_count = |count: usize, seconds: u64| {
            let deadline = std::time::Instant::now() + Duration::from_secs(seconds);
            loop {
                {
                    let _guard = FILES.lock().unwrap();
                    if read_manifest(&dir)
                        .map(|m| m.screenshots.len() >= count)
                        .unwrap_or(false)
                    {
                        return;
                    }
                }
                assert!(
                    std::time::Instant::now() < deadline,
                    "Expected screenshot {count}"
                );
                std::thread::sleep(Duration::from_millis(100));
            }
        };
        wait_count(1, 8);
        state.pause_recording().unwrap();
        std::fs::write(&control, "slide-b").unwrap();
        std::thread::sleep(Duration::from_secs(2));
        assert_eq!(read_manifest(&dir).unwrap().screenshots.len(), 1);
        state.resume_recording().unwrap();
        wait_count(2, 18);
        cancel.store(true, Ordering::SeqCst);
        thread.join().unwrap().unwrap();
        state.stop_recording();
        let manifest = read_manifest(&dir).unwrap();
        assert_eq!(manifest.screenshots.len(), 2);
        assert!(manifest.screenshots[1].timestamp - manifest.screenshots[0].timestamp >= 11.5);
        for shot in &manifest.screenshots {
            let path = image_path(&dir, shot).unwrap();
            assert!(read_image(&path, true)
                .unwrap()
                .starts_with("data:image/png;base64,"));
        }
        std::thread::sleep(Duration::from_secs(1));
        assert_eq!(read_manifest(&dir).unwrap().screenshots.len(), 2);
        std::fs::write(control, "close").unwrap();
    }
}
