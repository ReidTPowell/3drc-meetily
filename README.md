# 3DRC Meetily

Scientific meeting notes, illustrated research summaries, and a searchable
transcript library for the 3DRC team.

The team's independently maintained fork of
[Meetily](https://github.com/Zackriya-Solutions/meetily), based on upstream
**v0.5.0**. Upstream attribution and the MIT license are preserved.
See [the upstream README](README.upstream.md) for the original project.

## Added features

- Detailed scientific research and experimental-planning reports: methods,
  mechanisms, controls, uncertainty, decisions, and proposed experiments.
- Selected-window screenshots and screenshot extraction from imported videos.
- Vision-assisted figure selection and cropping, slide-canvas detection,
  panel framing, label guards, and comparison against the original image.
- Slide-grounded terminology corrections with original/corrected transcript
  views. Original transcripts and screenshots remain available.
- Illustrated HTML exports with embedded figure pixels.
- Configurable Zoom and alternative transcript folders, duplicate prevention,
  and optional automatic sync while the app is open.
- Local topic matching to group related conversations into sidebar folders.
- Light, Dark, and System appearance; speaker labels and background imports.
- Saved TAMU Gateway / TAMU AI Chat connections and OpenAI Codex browser sign-in.
- A Windows installer with a payload hash manifest and data-preserving uninstall.

The added native capture, image-processing, and media workflow is developed and
validated on **Windows x64**. Other platforms retain upstream code but have not
been validated for this fork's added native features.

## Windows installer

Download the Windows x64 setup executable from [3DRC Releases](https://github.com/ReidTPowell/3drc-meetily/releases).
The installer includes the modified app, Codex CLI, media tools, and local speaker models.
Rust, Node.js, and Python are not needed to install it. See the
[installation guide](docs/3DRC-WINDOWS.md), [provider setup](docs/3DRC-PROVIDERS.md),
and [audit limitations](docs/3DRC-SECURITY-AUDIT.md).

## Team setup

1. Run the Windows installer, or build the app below. Fully quit other Meetily instances before
   launching it: this fork currently retains upstream's `com.meetily.ai` profile
   and shares its meeting database. Back up existing data before switching builds.
2. Complete onboarding, select a local transcription model, and configure your
   own summary provider. **Provider connections** in Summary settings offers
   **TAMU Gateway**, **TAMU AI Chat**, and **OpenAI Codex**. Each TAMU connection
   retains its own API key and model. Codex offers **Sign in with ChatGPT**.
   Credentials and model weights are not in this repository.
3. In **Settings > General > Scientific images**, optionally enable image
   interpretation, enter a vision model supported by your gateway, then save and
   test it. GPT-4.1 has been exercised with synthetic material. Screenshot pixels
   and relevant transcript context go to that gateway during scientific reports.
4. Under **Transcript sources and conversation folders**, enable Zoom and/or a
   custom folder. Choose **Save and sync now**. Paths are per-user settings.
5. Enable topic folders and select Broader groups, Balanced, or Close matches.
   Grouping runs locally without moving original files.

Choose **Scientific Research and Experimental Planning** when generating a
report. Review scientific interpretations, quantities, and corrected terms
against the source figures before relying on them.

## Build on Windows

Install Git, Rust, Node.js, Python 3, CMake, LLVM/libclang, and Visual Studio 2022
Build Tools with **Desktop development with C++**. Set `LIBCLANG_PATH` if libclang
is not discoverable. The app requires Microsoft WebView2.

```powershell
git clone --branch 3drc https://github.com/ReidTPowell/3drc-meetily.git
cd 3drc-meetily
cd frontend
npx --yes pnpm@9.15.9 install --frozen-lockfile
cd ..
.\build-local.ps1 -Action Test
.\build-local.ps1 -Action Build
```

The build prepares `llama-helper` and stages FFmpeg and ONNX Runtime through the
existing pinned tooling. Output: `target/release/meetily.exe`. Place the helper,
templates, and runtime libraries alongside it; see
[Windows packaging](docs/3DRC-WINDOWS.md). Transcription models download separately.

Frontend checks from `frontend/`:

```powershell
npx --yes pnpm@9.15.9 run test:local
npx --yes pnpm@9.15.9 exec tsc --noEmit
```

Default branch: **3drc**. Upstream history is retained. See
[contribution guidance](CONTRIBUTING.md) before proposing upstream changes.

## Guides

- [Transcript sources and topic folders](docs/TRANSCRIPT-SOURCES.md)
- [Vision reports](docs/VISION-REPORTS.md)
- [Scientific template](docs/RESEARCH-PLANNING.md)
- [Screenshot capture](docs/SCREENSHOTS.md)
- [Video import](docs/VIDEO-IMPORT.md)
- [Speaker labels and background imports](docs/SPEAKERS-AND-BACKGROUND.md)
- [Architecture](docs/architecture.md) · [MIT license](LICENSE.md)

Public tests use synthetic material. Private recordings, transcripts,
screenshots, databases, and gateway credentials are not included.
