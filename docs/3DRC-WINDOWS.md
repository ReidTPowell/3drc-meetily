# Install 3DRC Meetily on Windows

Download the Windows x64 setup executable from
[the fork's Releases page](https://github.com/ReidTPowell/3drc-meetily/releases).
This is an unsigned community prerelease; read the
[audit and limitations](3DRC-SECURITY-AUDIT.md).

1. Fully quit Meetily from its tray menu. Back up your library before upgrading.
2. Run setup. The default location is `%LOCALAPPDATA%/Programs/3DRC Meetily`.
   It installs for the current Windows user.
3. Launch **3DRC Meetily** from its desktop or Start menu shortcut.
4. Complete onboarding if needed, download a local transcription model, and
   [configure a summary provider](3DRC-PROVIDERS.md).

Rust, Node.js, and Python are not needed for installation. Setup includes the
app, official Codex CLI, FFmpeg, ONNX Runtime, speaker-separation runtime and
models, templates, licenses, and app-local Microsoft Visual C++ runtime files.
If WebView2 is absent, Microsoft's signed Evergreen bootstrapper installs it;
that step requires internet access. Transcription models are downloaded on demand.

No 3DRC code-signing certificate is configured. Verify the download against
`SHA256SUMS.txt`. Managed Windows machines may require administrator approval.
The [signing setup guide](3DRC-SIGNING.md) describes the opt-in pipeline and
the verified identity required before publishing a signed release.

Uninstall through Windows **Installed apps > 3DRC Meetily**, or `Uninstall.exe`
in its program folder. Uninstall removes the installed program files and its
shortcuts. Meetings, recordings, settings, downloaded models, and unknown files
placed inside the program folder are preserved. No personal profile is packaged.
Updates are installed from this fork's releases; upstream automatic updates are disabled.

## Transcription acceleration

Starting with 0.5.1-3drc.3, the standard Windows installer prefers GPU processing
for local Whisper transcription. It uses Vulkan on compatible NVIDIA, AMD and
Intel GPUs, and automatically uses CPU when the loader, driver or a compatible
GPU is unavailable. Returned GPU model-initialization errors also retry on CPU.
No CUDA toolkit, Vulkan SDK or graphics-driver installer is bundled or required
for CPU fallback. A compatible graphics driver supplies Vulkan for GPU use.

Settings > Transcription shows the actual backend and GPU after the model loads.
Before loading, it shows the GPU preference rather than claiming GPU use.
Whisper uses one GPU, not all GPUs in a multi-GPU system. Parakeet still uses its
separate CPU ONNX runtime; cloud transcription and summary providers run remotely.

## Build the installer

Follow the root README's source-build prerequisites, then run:

```powershell
# Developers: use an installed Vulkan SDK, or prepare pinned build tools locally.
.\scripts\prepare-vulkan.ps1
.\build-local.ps1 -Action Test
.\build-local.ps1 -Action Build
python installer/build-windows.py
```

The script checks download hashes, validates signatures for Microsoft
prerequisites, stages an explicit file allowlist, and produces setup,
`payload-manifest.json`, and `SHA256SUMS.txt` in `release-artifacts/`.
Its verified download cache is in the sibling `build-tools` directory.
Debug symbols, app data, settings, recordings, logs, and private maintenance
jobs are excluded. Release compiler paths are remapped to remove user names.
The packaging guard requires Vulkan in the PE delay-load table, keeping it
optional at application startup. `-Acceleration Cpu` is available for local
development; the standard release installer is built with `Auto`/Vulkan.

For automated validation, `/S /QA /D=<isolated folder>` installs silently without
normal shortcuts or Installed apps registration. The QA marker makes its
uninstaller preserve normal registration. Use a disposable program folder.

## Runtime layout for developers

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
| `LICENSE.md` | `LICENSE.txt` |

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
