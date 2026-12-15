# Retrospective video import

Open **Import Audio/Video**, or drop a completed local recording onto Meetily. Select the
file and confirm the meeting title. The importer supports MP4, MOV, MKV, WebM,
M4V, AVI, WMV, MPG and MPEG containers, plus the existing audio formats.
Individual codecs must be supported by the bundled FFmpeg. The existing
20 GB file limit applies. The recording must contain an audio track.

Three explicit options are available before you click **Import**:

- **Extract slide-change screenshots from the video** (on by default for video).
- **Separate voices locally**, with an optional expected speaker count.
- **Generate scientific report after import** (on by default).

Clicking Import copies the source into a new, unique meeting folder. Video is
retained as `source_video.<extension>`; the first audio track is extracted to
`audio.wav` locally, with 16 kHz mono PCM for playback and transcription. Audio
start offsets are preserved with silence so transcript and screenshot times
refer to the same recording timeline. The original selected file is unchanged.

For screenshots, the importer scans the full video frame at two samples per
second, using the same visual-change detector as live capture. It saves the
initial frame and settled changes, with one second of stability and a minimum
ten-second gap. Frames are PNGs at their original aspect ratio, up to 2,560 pixels
wide. Screenshot timestamps correspond to the selected frame's video time.
They appear in the existing Screenshots gallery with transcript navigation.

This detects visual changes, not slide meaning. Continuous motion, camera
tiles, animations or moving overlays can prevent a frame from settling. Full
video frames are used; this version does not offer a video-region crop selector.
Short slides or changes below the detector threshold can be missed. The full
source video remains in the meeting folder for review.

Audio then follows Meetily's existing local speech detection and transcription
pipeline, using the model/language chosen in the import dialog. If no speech is
detected, the meeting and screenshots are saved with a warning; automatic report
generation is skipped. Video files without an audio stream are rejected clearly.

If report generation is selected and transcripts were created, Meetily schedules
**Scientific Review and Discussion** for the saved meeting using your
configured summary model. On this machine that is TAMU Gateway Ornith-1.5. Local
Windows OCR supplies screen text; images and video are never uploaded. See
[SCIENTIFIC-REPORTS.md](SCIENTIFIC-REPORTS.md) for the nine-section format,
evidence limits, editing, rich copy and illustrated HTML export.

Report generation is scheduled by the native worker and continues without the
meeting page open. Use **Run in background** to close the dialog and keep using
Meetily. See [SPEAKERS-AND-BACKGROUND.md](SPEAKERS-AND-BACKGROUND.md) for voice
labels, renaming, progress, cancellation and background processing limits.

The report option is specific to the import you activate and does not change the
Auto-summary preference for live recordings. With the option unchecked, generate
the report later from the saved meeting. Failed summary generation leaves the
imported meeting intact so it can be retried.

Cancel stops the FFmpeg subprocess and removes the new staging folder. Import
failures before database commit also clean up that folder; existing meetings
are not reused or removed. Importing and live recording are mutually excluded
to protect the shared transcription engine. Stop and save a live recording
before importing, or finish/cancel an import before starting a live recording.

## Validation

Synthetic fixtures are used rather than private meetings. The opt-in native
tests exercise actual FFmpeg frame extraction, source audio extraction,
Parakeet transcription, SQLite persistence, local OCR, cancellation, failed-file
cleanup, stream detection and audio/video timeline alignment. A separate opt-in
gateway step can summarize the synthetic imported transcript and OCR text.
Set `MEETILY_TEST_VIDEO`, `MEETILY_TEST_MODELS` and `MEETILY_TEST_ORT` to the local
fixture MP4, installed model directory and bundled ONNX Runtime DLL. Ensure
bundled `ffmpeg.exe` is on the test process PATH. Run the manifested native test
executable with the appropriate test name and `--ignored --nocapture`:

`frontend/tests/fixtures/MakeVideoFixture.ps1` creates the 24-second synthetic
speech/two-slide MP4 with Windows speech synthesis and the supplied FFmpeg path.
It never captures a screen, microphone or meeting.

```text
screenshots::video::tests::synthetic_video_frames_and_cancellation
audio::media_import::tests::synthetic_streams_and_audio_timeline
audio::import::tests::synthetic_video_import_end_to_end
```

Set `MEETILY_TEST_SUMMARIZE=1` only for the explicit synthetic gateway test; it
uses the existing `TAMUS_AI_GATEWAY_API_KEY` without printing it. All synthetic
meeting files/database rows are isolated under temporary test folders.
