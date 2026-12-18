# 3DRC release security review

Date: December 16, 2026. Scope: the Windows x64 community prerelease,
current fork source, its inherited Git history, connection handling, and the
installer payload. This is a targeted review, not a penetration test or a claim
that all dependencies are free of vulnerabilities.

## December 18 scientific-summary follow-up (0.5.1-3drc.4)

A synthetic request reproduced HTTP 400 with the selected GPT-6.1-Sol model
through TAMU Gateway: its error identified the saved temperature parameter.
The same authenticated connection accepted a compatible request. Summary
requests now use completion-token limits and omit unsupported sampling controls
for known newer OpenAI reasoning families. Unknown aliases can negotiate only
explicitly rejected optional parameters, at most three retries, against the same
endpoint and model. Authentication, allowance and arbitrary HTTP errors are not
retried by this compatibility path. Error messages distinguish request format,
context limits, model access, authentication and rate limits without displaying
provider response bodies or private source text. Saved settings are preserved.

Scientific heading recognition accepts ordinary punctuation variants, retains
numbered subheadings within their parent section, and ignores code fences.
An incomplete scientific report gets one source-grounded structural repair,
using the original transcript, approved visual evidence and required headings.
The repair must pass the same completeness guard. Truncated completions still
fail; incomplete output cannot replace a saved report. The error now describes
preservation accurately even when there was no previous report.

All 54 targeted native checks passed, including mocked HTTP parameter retries,
repair success and failure, cancellation, heading parsing and save arbitration.
A separate opt-in live test used the production scientific processor with the
selected Gateway GPT-6.1-Sol model and synthetic material. It returned all nine
sections and retained the checked sample count, owner and deadline. No private
meeting content was used for that validation. No dependencies, authentication
storage, screenshot destinations or GPU execution paths were changed.

All 44 local frontend regression tests passed. The optimized Windows build and
installer source/payload guards passed. An isolated install/uninstall verified
all 51 payload hashes and preserved an unrelated sentinel. Exact comparisons
against saved credentials passed for 1,036 source files and 54 extracted/test
files. Gitleaks found no source leaks. Private test reports, logs, databases and
credentials are excluded from publication. These targeted checks do not replace
the inherited dependency review below.

The final installer was installed in place and all 51 installed payload hashes
matched. The app relaunched with its bundled frontend and preserved the selected
Gateway model. A normal desktop retry of a previously failed meeting completed
and saved all nine scientific sections. That private report was checked locally
and was not published. All 114 previously completed reports and every original
transcript row still matched the private pre-update backup.

Related upstream work: [issue 364](https://github.com/Zackriya-Solutions/meetily/issues/364)
and [PR 577](https://github.com/Zackriya-Solutions/meetily/pull/577) cover newer
OpenAI token and sampling compatibility. This is a focused fix to this fork's
existing Windows implementation plus its scientific-report validation. No
upstream PR, issue or comment was posted. The inherited dependency findings and
unsigned-preview limitations below still apply.

## December 17 GPU follow-up (0.5.1-3drc.3)

The standard Windows Whisper build now prefers Vulkan GPU processing and falls
back to CPU when no compatible GPU, loader or driver is available. GPU context
initialization errors returned to Rust retry on CPU. Vulkan is delay-loaded;
packaging rejects a build that makes its loader a mandatory startup dependency.
The app reports the backend actually loaded, rather than inferring GPU use from
the graphics-card name. Parakeet remains on its separate CPU ONNX runtime.

Ash 0.38 adds dynamically loaded Vulkan discovery. The existing whisper-rs-sys
0.11.1 build inputs are vendored with upstream licenses and revision metadata.
A narrow native patch makes backend registration return an empty GPU catalog
when Vulkan initialization fails, instead of aborting or throwing across Rust
FFI even for a CPU context. See [the patch notes](../vendor/WHISPER-PATCH.md).
This does not recover every driver-level failure during GPU inference.

Validation on an RTX A6000 used the selected large-v3-turbo model and locally
generated synthetic speech. Separate processes successfully transcribed with
GPU enabled, with all GPUs hidden, and with the Vulkan driver unavailable via
per-process loader settings. The tests did not uninstall or alter the system
driver. The GPU run loaded 1.6 GB of model buffers on Vulkan0 and completed the
model-load/transcription check in about six seconds. This is a smoke test,
not a general performance benchmark. The original fallback tests caught a
native missing-driver crash; the patched build passed the same test.

All 44 frontend tests and 60 native checks passed, including the three hardware
and fallback cases. Build tools can be prepared from checksum-pinned public
Shaderc/Khronos sources in a local cache. No SDK or graphics driver is installed
on end users' computers. No private speech was used in these checks. Existing
dependency findings and unsigned-preview limitations remain applicable; this
follow-up is not a full new dependency audit.

The GPU installer also passed isolated install/uninstall validation, with all
51 payload hashes matching and an unrelated sentinel preserved. The installed
GPU app starts with its bundled frontend. Exact saved-credential comparisons
passed for 1,036 source files and the extracted payload; Gitleaks found no leaks.
The existing library's transcript rows and summary results were unchanged by
installation, and a private database backup was retained.

Related upstream work was checked: [PR 709](https://github.com/Zackriya-Solutions/meetily/pull/709)
adds CUDA/Parakeet support, while [issue 975](https://github.com/Zackriya-Solutions/meetily/issues/975)
reports Linux Vulkan/CPU fallback problems. This Windows update retains the
selected Whisper model and adds a universal Vulkan preference with tested CPU
fallback, rather than adopting the separate Parakeet/CUDA implementation.

## December 17 provider follow-up (0.5.1-3drc.2)

The Windows connection update requests non-streamed JSON explicitly, including
image-analysis calls, because TAMU AI Chat defaults to SSE. Provider dropdowns
load model IDs from the configured endpoint or the official Codex CLI model
catalog. Model discovery does not follow HTTP redirects, returns only model
names/IDs, limits response size, and validates the host for TAMU presets. Saved
credentials remain separate and protected as described below.

After the user completed browser sign-in, native authenticated tests verified
model discovery and a complete synthetic response for TAMU AI Chat, TAMU Gateway,
and Codex on Windows. No meeting material was used. Sign-in now activates Codex;
a separate synthetic connection test distinguishes authentication from a working
summary backend. Coding tools, Code Mode, plugins and connectors are disabled
for Codex summary requests. Account permissions and quotas still apply.

All 41 frontend regression tests passed. Focused native connection, credential,
LLM-client and screenshot tests passed, including the opt-in authenticated
smoke test. Gitleaks found no leaks in the updated source. Dependency versions
were not changed, so the inherited findings below remain unresolved. The release
remains unsigned and is intended as a community preview.

The updated installer passed isolated install/uninstall validation, all 49
payload hashes matched, and uninstall preserved an unrelated sentinel file.
Exact comparisons against locally saved credentials found no matches in 622
source files or 52 extracted installer/test files. No credential values were
printed. These checks supplement the December 16 review; they are not a new
full dependency audit or penetration test.

Related upstream work was checked: [PR 935](https://github.com/Zackriya-Solutions/meetily/pull/935)
adds separate macOS ChatGPT-plan support; [issue 346](https://github.com/Zackriya-Solutions/meetily/issues/346)
concerns model-choice preservation. This update fixes this Windows fork's existing
provider flow and adds per-connection model catalogs; it is not an upstream PR.

## Private data and publication

- Reviewed 613 historical commits and 3,128 Git blob objects. Exact comparisons
  against locally configured credentials found no credential matches in those
  historical blobs or the current source. No credential values were printed.
- Gitleaks 8.30.0 found nine historical matches for inherited upstream PostHog
  public client ingestion keys. Exact reviewed fingerprints are recorded in
  `.gitleaksignore`; arbitrary future findings are not suppressed. The current
  source is clean after removing obsolete backups and upstream key literals.
- Removed an inherited legacy environment file and an old runtime log from the
  current source. They remain in upstream history; the fork's new commits did
  not introduce personal meeting data. History was not rewritten.
- Ignore rules now cover environment files, rotated logs, credentials,
  certificates, auth caches, generated programs and release staging.
- Installer packaging reads only explicit build resources and verified public
  dependencies. It does not read the application profile, Zoom folder,
  recordings, database, screenshots, transcripts, settings, logs, or bulk jobs.
  Debug symbols and private maintenance executables are excluded.
- The release includes file sizes and SHA-256 hashes in `payload-manifest.json`
  and an installer checksum in `SHA256SUMS.txt`.

## Changes made during review

- Removed the upstream updater endpoint, signing key, native plugin registration
  and capability. About opens this fork's releases. Automatic installation is
  disabled rather than trusting the upstream application's update feed.
- Disabled the inherited upstream analytics connection. Removed configuration
  objects from console diagnostics and response bodies from provider errors,
  which may otherwise contain access-session details or private content.
- New TAMU presets validate their HTTPS host before saving. Keys for presets
  and newly saved custom-server settings use Windows DPAPI. The two TAMU
  connections retain separate credentials and models.
- Codex uses the official checksum-pinned CLI, a dedicated home, and Windows
  credential storage. It receives no unrelated process credentials. Summary
  runs exclude user coding config, connectors, plugins, shell/browser/computer
  tools and web search, use an empty temporary workspace, and do not persist
  session rollouts. Prompt text is sent through standard input. Output errors
  are sanitized; incomplete responses cannot become successful summaries.
- Release build paths are remapped, development-only speaker fallbacks are
  excluded, and the executable's PDB reference contains only a file name.
- FFmpeg's archive and Windows executable are verified before extraction/use.
  Codex, NSIS, ONNX Runtime, and diarization assets are checksum-pinned.
  Microsoft WebView2 and VC runtime files require valid Microsoft signatures.
- Updated compatible Rust and JavaScript dependencies, including the editor's
  paste handling, Tiptap attributes, HTTP/TLS, archive processing, Next.js and
  build tooling. Preserved the matching llama.cpp native binding version.

## Remaining findings and limits

The prerelease does **not** have a clean dependency bill of health. The inherited
BlockNote integration still requires Zod 3.25.76. Its oversized constrained
collection validation has a high-severity advisory; the published fix is in
Zod 4. A forced major-version override was avoided because it would violate the
editor's dependency contract. This needs an editor migration and regression
testing. Do not treat generated/imported content as trusted executable input.

Rust's dependency graph also retains legacy findings: SQLite through SQLx 0.8,
legacy TLS/HTTP/root certificates through the disabled analytics library,
`atty`, `ringbuf`, RSA, and unmaintained date/Unix integration crates. Some are
platform-specific or have exploit preconditions unlike this app's use; that is
not evidence they are all harmless. A later dependency migration is required.
The direct application HTTP client uses the updated TLS stack. The archive
build dependency was upgraded and downloads remain hash-verified. No database
file supplied by another party was tested as an adversarial input.

The installer is unsigned. No signing identity or updater signature is claimed.
The missing-WebView2 first-install path needs network access and was not tested
by removing the user's existing Microsoft runtime. Fresh Windows hardware,
microphone/system capture, and every GPU configuration were not retested.

Legacy provider key columns and old backups may still contain plaintext keys
locally. DPAPI protects newly saved custom/preset keys, not the entire database
or its backups. Codex auth is managed by the CLI's OS credential store. Treat
the application profile and backup copies as private and do not publish them.

Provider UI and signed-out Codex CLI behavior use synthetic tests. A user must
complete browser authentication; no authentication dialog was automated. Live
TAMU AI Chat and authenticated Codex summaries remain account-dependent checks.
Image interpretation retains its own explicit endpoint approval. Changing a
summary provider does not authorize silent image transfer to another provider.

The upstream repository's full ESLint baseline contains existing errors. Release
build lint targets the new provider panel and type-checks every route; native
tests and the complete local frontend regression suite are separate checks.
This limited lint scope is explicit in `next.config.js`.

## Verification results

- 74 affected native tests and all 39 local frontend regression tests passed.
  The provider panel also passed its final focused UI test run.
- The optimized Windows build and static frontend type/build checks passed.
  Both locally built executables contain zero occurrences of the build user's
  name in UTF-8 or UTF-16, and the packaging guard rejects local profile paths.
- The final JavaScript audit reports one high-severity finding (Zod), with no
  critical, moderate, or low findings. The full Rust graph has 13 package
  versions with advisories, including the remaining categories listed above.
- The installer was run silently in an isolated QA folder. All 49 payload
  file hashes matched the manifest. A credential/private-marker scan of 53
  extracted/test files found no matches. Uninstall removed every payload file
  while preserving an unrelated sentinel file and a separate synthetic profile.
- Normal per-user installation completed successfully and created the new
  3DRC Meetily shortcuts. The existing library was not packaged or removed.
- Final native UI automation was blocked by the desktop helper error
  `failed to activate captured window`, including after one recovery retry.
  The older running app was left open to preserve potential unsaved edits.
  Quit other Meetily versions before launching the new shortcut and completing
  Codex sign-in. No authenticated cloud summary is claimed as verified.

Use [the Windows guide](3DRC-WINDOWS.md) for installation and data-preserving
uninstall, and [provider setup](3DRC-PROVIDERS.md) for connection behavior.
