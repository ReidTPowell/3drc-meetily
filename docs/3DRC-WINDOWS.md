# Windows runtime layout

After a successful source build, package only application resources, never the
app-data or recordings directories. Start with an empty output folder.

| Build resource | Place alongside the application as |
| --- | --- |
| `target/release/meetily.exe` | `meetily.exe` |
| `target/release/llama-helper.exe` | `llama-helper.exe` |
| `frontend/src-tauri/binaries/ffmpeg-x86_64-pc-windows-msvc.exe` | `ffmpeg.exe` |
| `frontend/src-tauri/binaries/onnxruntime/onnxruntime.dll` | `onnxruntime.dll` |
| `frontend/src-tauri/binaries/onnxruntime/onnxruntime_providers_shared.dll` | `onnxruntime_providers_shared.dll` |
| `frontend/src-tauri/binaries/onnxruntime/onnxruntime-LICENSE.txt` | `onnxruntime-LICENSE.txt` |
| `frontend/src-tauri/templates/` | `templates/` |
| `LICENSE.md` | `MEETILY-LICENSE.md` |

For optional local speaker diarization, run `python prepare-diarization.py` and
copy `local-runtime/diarization/` alongside the app. It includes the pinned
inference runtime, model artifacts, attribution, and licenses. Recording and
transcript imports do not require it.

FFmpeg and model distributions have their own license and source-distribution
requirements. Preserve their supplied attribution and licenses when distributing
binaries. Model weights and generated executables are not stored in Git.

Each user's first run creates `%APPDATA%/com.meetily.ai`. This fork retains the
upstream application identifier for compatibility. Back up existing Meetily data
before switching builds; run one instance at a time. Template overrides under
`%APPDATA%/Meetily/templates` take precedence over bundled templates.

`install-local.ps1` can stage a built app and prepared speaker runtime into
`%LOCALAPPDATA%/MeetilyScreenshots`, backing up an existing database first. It
creates a **Meetily Screenshots** desktop shortcut. Builds produced with
`--no-bundle` are unsigned executables, not signed installers.
