The vendored `whisper-rs-sys` is crates.io version 0.11.1, the binding already
used by this application. Build inputs and upstream licenses are retained.
The original package's `.cargo_vcs_info.json` records its upstream revision.

The only native source patch is in `ggml-vulkan.cpp`. Backend registration
runs even for CPU-only contexts. Missing Vulkan loaders, failed Vulkan driver
initialization, or an empty device catalog must therefore register zero GPU
devices instead of aborting or throwing an exception through Rust FFI. Windows
links the loader with delay loading, so computers without Vulkan can start.

This does not turn arbitrary Vulkan compute errors into recoverable errors.
The application probes the driver before GPU model initialization, retries
returned model-initialization errors on CPU, and reports the actual backend.
GPU execution, hidden-GPU fallback, and missing-driver fallback are validated
in separate processes using synthetic speech.
