# Validation — 2026-12-15

Validated on Windows x64 with a packaged Tauri application, not only a browser
development server.

- `build-local.ps1 -Action Test`: **70 passed** across transcript sources,
  screenshots/crops, scientific reports, summary templates, LLM responses,
  media/import handling, and speaker-label logic. Optional hardware/network
  integration tests are excluded from this count.
- `pnpm@9.15.9 run test:local`: **37 passed** in isolated Bun suites, including
  source settings, folder/search behavior, appearance, screenshot controls,
  recording shutdown, background imports, and illustrated report round trips.
- `pnpm@9.15.9 exec tsc --noEmit`: passed.
- Production Next.js export and optimized native CPU build: passed.
- Opt-in live vision-gateway crop test: **1 passed**, using a synthetic scientific
  slide inside a large dark border. All four desktop margins were removed from
  the actual rendered PNG.
- Packaged-app checks exercised automatic source import, persisted source paths,
  local topic-folder membership, and General settings controls.
- Scientific figure references retain explicit normalized crop bounds; the
  report and original screenshots remain separate.

Synthetic tests verify Zoom speaker/time parsing across midnight, VTT/SRT and
plain text, duplicate prevention across paths, preservation of existing imports
after source edits, and grouping without weak-overlap chaining. Source folders
and gateway credentials are per-user configuration and are not committed.

No live microphone or Zoom call was recorded during this validation. Native
capture and these added workflows have not been validated on macOS or Linux.
Model-selected crops and vocabulary-based grouping still require review when
scientific labels or project terminology are ambiguous.

Upstream searches found existing theme proposals including
[PR 900](https://github.com/Zackriya-Solutions/meetily/pull/900),
[PR 575](https://github.com/Zackriya-Solutions/meetily/pull/575), and
[PR 373](https://github.com/Zackriya-Solutions/meetily/pull/373).
This is a separate team fork; it does not submit a competing upstream PR.
