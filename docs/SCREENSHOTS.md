# Manual recording with screenshots (Windows)

The updated build can interpret these screenshots through the configured
gateway when scientific image analysis is enabled. See
[Vision reports](VISION-REPORTS.md) for automatic relevance selection, figure
cropping and transcript terminology corrections. The original capture-only
description below applies when that feature is disabled.

This local extension is based on Meetily Community Edition 0.5.0. It adds screenshots
to an ordinary microphone/system-audio recording. It does not join Zoom, schedule
meetings, run a bot, save screen video, or send images to an AI service.
Scientific reports use local Windows OCR and send extracted text with the transcript
to the configured summary provider. Crops are embedded locally in the rich report.
The existing summary provider and its credentials are unchanged.
For previously recorded meetings, use [Import Audio/Video](VIDEO-IMPORT.md) to
extract audio, slide-change screenshots and a scientific report retrospectively.

## Use

1. Join your meeting normally in Zoom. Restore the window you want to capture.
2. Open Meetily and click **Capture screenshots** above the recording controls.
3. Choose **Window** or **Entire monitor** and explicitly select a source. Check
   the preview and optionally drag across the shared slides
   to exclude participant videos, chat, and other moving content.
4. Click **Use this source**, then click Meetily's existing **Record** button.
   Previewing and selecting a source do not start recording.
5. Pause/resume or stop using Meetily's normal controls (including tray controls).
6. In the saved meeting, expand **Screenshots** above the transcript. Click an image
   to enlarge it, delete it, or jump to the corresponding transcript position.
7. Generate a summary with **Scientific Review and Discussion** selected. Ornith
   receives transcript and local OCR text. Images stay local. See
   [SCIENTIFIC-REPORTS.md](SCIENTIFIC-REPORTS.md) for the standard report, editing,
   rich copy and illustrated HTML export. Meetily's Auto-summary preference applies.

Source selection is session-only. Select it again before another recording, or
choose **Audio only** to clear it. There are no timers that start recordings.

## Capture behavior

- The Windows Graphics Capture backend captures only the explicitly selected
  window, monitor, or cropped region. Window and monitor IDs are distinguished by
  a tagged target, so equal numeric IDs cannot select the wrong source type.
- An initial image is saved, followed by settled visual changes (one second of
  stability, a minimum ten seconds of active recording between images).
- RGB thumbnails are compared in memory at roughly two samples per second. Changes
  affecting fewer than 3% of thumbnail pixels are ignored. Cursor motion and small
  updates usually fall below this threshold; this is not semantic slide detection.
- Continuously animated video may never settle. Select the slide region rather
  than participant videos. Keep Zoom's shared-content layout consistent with the
  selected crop. Normalized crop coordinates follow window resizing.
- Closing/minimizing the selected window, disconnecting the selected monitor,
  or a capture/disk error stops screenshots
  with a visible warning. Audio continues. Capture never switches to another
  window or display. Entire-monitor capture includes all visible apps on that display.
- Screenshot timestamps use the same Windows recording clock as transcripts,
  including pause gaps; capture and cooldown are suspended during pauses.
- Stopping joins the screenshot worker before the meeting is finalized. The image
  backend has a three-second frame timeout; Stop may briefly wait for an in-flight
  frame or image write.

## Zoom audio

Screenshot source selection does not limit audio to a window or monitor. Meetily
captures the microphone and the selected Windows speaker/output endpoint using
WASAPI loopback, then sends their mix to the audio recording and speech pipeline.
This captures Zoom's remote participants even when you use headphones, provided
Zoom plays through the same output endpoint selected in Meetily Recording Settings.

By default Meetily uses the Windows default microphone and output. On this machine,
the Windows console, multimedia, and communications defaults all point to the same
speaker endpoint, and all microphone roles likewise match. If you change Zoom to
a different headset/speaker, select that same output in Meetily. System capture
also includes other sounds playing through that output. Zoom must be connected
to computer audio for a meeting's sound to reach the output.

Opening Zoom alone never starts capture. Use Record/Pause/Stop in Meetily.

## Files and compatibility

Images are PNGs in `<meeting folder>/screenshots/`, with a versioned `manifest.json`
containing UUID filenames, transcript-relative timestamps, and image dimensions.
The index is replaced atomically after each image. No SQLite migration is required;
old meetings remain usable and have no gallery when no screenshots exist.

Deleting a screenshot removes its file and index entry. Deleting a meeting removes
its indexed screenshot files before deleting its database record. Only files in
the meeting's screenshot index are removed; unrelated files are left untouched.
The original upstream behavior for retaining audio folders is unchanged.

For this machine's incomplete first-run setup, `prepare-local-transcription.py`
installs the default Parakeet v3 int8 model from Meetily's pinned Hugging Face
revision and verifies all artifact sizes and LFS SHA-256/Git blob hashes.
After installation and with Meetily closed, `finish-external-setup.py` can complete
the first-run workflow using an existing custom OpenAI summary provider. It backs
up the onboarding state and accurately marks the local summary model as absent;
it does not replace the configured provider, change permissions, or start recording.

## Build and checks

Use Rust 1.88 or newer, Node.js, pnpm 9.15.9, Visual Studio Build Tools with Desktop
development with C++, CMake, Git, and libclang. See [BUILDING.md](BUILDING.md) for the
native dependencies. Screenshot support is compiled only on Windows.

`build-local.ps1` initializes the Visual Studio developer environment, builds and
stages `llama-helper` from source, then runs the selected operation:

```powershell
.\build-local.ps1 -Action Check
.\build-local.ps1 -Action Test
.\build-local.ps1 -Action Dev
.\build-local.ps1 -Action Build
```

The script normalizes migration SQL files to CRLF before compilation to match the
checksums embedded by the official Windows 0.5.0 installer. Source archives use LF.
The SQL itself and the migration records in the user's database are not changed.

`Build` uses `tauri:build:local` to produce an executable without publishing or
creating signed updater artifacts. The helper, FFmpeg, ONNX runtime, and templates
must accompany a portable executable. The standard Windows resource configuration
is retained. This is a local CPU build, not the official Vulkan distribution.

Set `LIBCLANG_PATH` to a directory containing `libclang.dll`. On this development
machine, the script also detects the isolated wheel under
`../build-tools/libclang/clang/native` (installed with
`python -m pip install --target ../build-tools/libclang libclang`). It does not
modify the global PATH or copy the installed app's speech helper.

Frontend checks, from `frontend/`:

```powershell
npx --yes pnpm@9.15.9 exec tsc --noEmit
npx --yes pnpm@9.15.9 run build
npx --yes bun test tests/components/screenshot-capture-controls.test.tsx tests/components/screenshot-gallery.test.tsx tests/components/recording-controls-stop.test.tsx tests/components/recording-state-shutdown.test.tsx
```

The native screenshot tests cover change thresholds, cooldown/settling, manifest
replacement, and invalid crop/path rejection. End-to-end validation must also
exercise a restored Zoom shared-content window, pause/resume, Stop, window loss,
meeting reload/deletion, and a real audio/transcription session on Windows.

On Windows, the test runner embeds the Common Controls v6 manifest into Cargo's
library test executable before running it. This avoids a loader entry-point error
in Wry; the normal Tauri application build embeds its own manifest.

There is also an opt-in synthetic-window capture test. Compile
`frontend/tests/fixtures/ScreenshotFixture.cs` with the .NET Framework C# compiler,
launch it, and set `MEETILY_FIXTURE_TITLE` to `Meetily screenshot fixture local-test`
and `MEETILY_FIXTURE_CONTROL` to the `fixture-control.txt` beside its executable.
Run the manifested test executable with
`screenshots::native::tests::captures_fixture_with_pause_cooldown_and_stop --ignored`.
It verifies real window capture, source identity, image encoding, pause/resume,
cooldown, and stop, using an in-memory recording state without opening audio devices.
