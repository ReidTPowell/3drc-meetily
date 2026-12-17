# Bundled components

3DRC Meetily is a community fork, not an official TAMU or OpenAI product.
Meetily and fork source: https://github.com/ReidTPowell/3drc-meetily (MIT).
The payload manifest records every installed payload file and its SHA-256.

- OpenAI Codex CLI 0.177.4: Apache-2.0. The included CLI is unmodified.
  License: licenses/CODEX-LICENSE.txt. Notice: licenses/CODEX-NOTICE.txt.
  Source: https://github.com/openai/codex/tree/rust-v0.177.4
- FFmpeg 8.0.1 essentials by Gyan Doshi: GPLv3. Runs as a separate program.
  License and build configuration: licenses/FFMPEG-LICENSE and licenses/FFMPEG-README.txt.
  Binary distribution: https://github.com/GyanD/codexffmpeg/releases/tag/8.0.1
  FFmpeg source: https://github.com/FFmpeg/FFmpeg/tree/n8.0.1
  Build/library information and source links: https://www.gyan.dev/ffmpeg/builds/
- ONNX Runtime 1.22.0: MIT. License: onnxruntime-LICENSE.txt.
  Source: https://github.com/microsoft/onnxruntime/tree/v1.22.0
- sherpa-onnx 2.0.4: Apache-2.0. License: diarization/SHERPA-LICENSE.
  Source: https://github.com/k2-fsa/sherpa-onnx/tree/v2.0.4
- Pyannote segmentation model: MIT. License and model information:
  diarization/segmentation-LICENSE and diarization/segmentation-README.md.
- NVIDIA NeMo TitaNet speaker embedding: Apache-2.0.
  License: diarization/NEMO-LICENSE. Model source:
  https://github.com/k2-fsa/sherpa-onnx/releases/tag/speaker-recongition-models
- llama.cpp and llama-cpp-rs: MIT, compiled into the separate llama-helper.
  Sources: https://github.com/ggml-org/llama.cpp and https://github.com/utilityai/llama-cpp-rs
- Microsoft Visual C++ runtime files are redistributed under the Visual Studio
  redistributable license. Microsoft WebView2 is installed using Microsoft's
  signed Evergreen bootstrapper and is governed by Microsoft's terms.
  https://learn.microsoft.com/microsoft-edge/webview2/concepts/distribution

The frontend and native dependency versions are recorded in pnpm-lock.yaml and
Cargo.lock in the release source. These components retain their original licenses.
Optional transcription models are downloaded by the app, not included as user data.

## Vulkan device detection

The Windows GPU build includes Ash (Vulkan bindings), under the MIT license.
See `licenses/ASH-LICENSE-MIT.txt`. Vulkan drivers are supplied by the user's
graphics vendor; no graphics driver or SDK is installed by 3DRC Meetily.
