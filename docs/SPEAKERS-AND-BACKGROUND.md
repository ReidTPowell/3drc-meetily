# Local speakers and background processing

In **Import Audio/Video**, **Separate voices locally** is on by default. Leave
Expected speakers blank for automatic clustering, or enter a known count from
1 to 32. The local diarization stage detects voice turns before transcription;
the importer splits speech regions at those turns and saves speaker labels with
the transcript. It uses sherpa-onnx 2.0.4, pyannote segmentation 3.0 and NVIDIA
TitaNet-small embeddings on CPU. Audio never leaves the computer for this stage.

The labels **Speaker 1**, **Speaker 2**, etc. represent voice clusters within
that recording. They are not verified identities or names, and do not identify
a person across different meetings. Short turns, similar voices, noise, echo and
overlapping speech can cause errors. Mixed or weak attribution is marked as
unclear. This labels speech; it does not isolate overlapping voices into separate
audio tracks.

For an existing saved recording, open the meeting's **Speakers** section and
click **Separate voices**. This analyzes the saved audio and labels existing
transcript segments. Segments spanning multiple voices can remain unclear.
It does not overwrite the transcript text. You can leave the page while it runs
and return to check its progress. Cancel analysis stops the local worker.

Edit a label's name and click **Save name** to rename that speaker throughout the
meeting. Names are scoped to the selected meeting. Copied transcripts and newly
generated summaries include those labels. Regenerate an existing summary after
renaming if you want the updated names in the report. Re-analyzing voices resets
the labels, as stated on the button.

## Background import and reports

Click **Run in background**, close the import dialog, or press Escape while an
import runs. The native worker continues while you browse Meetily. A floating
status card shows the import's stage and overall progress; **Details** reopens
the job. Closing the dialog does not cancel it. **Cancel import** explicitly
requests cancellation and the status remains active until the worker stops.

With **Generate scientific report after import** checked, the native importer
starts the report after saving the meeting. No meeting page needs to be open.
The status card follows report generation, and completion offers an **Open
meeting** action. A background completion does not navigate away from the page
you are using. Report failure leaves the imported meeting intact for retry.

Minimizing Meetily or hiding its window to the tray keeps processing running.
Keep Meetily running until jobs finish; fully quitting the application or turning
off the computer ends its workers. A webview reload recovers native import status
within the same application process; a full application restart does not resume
an unfinished import. Live recording and audio/video imports remain mutually
excluded to protect their shared transcription engine.

## Local runtime and reproducibility

Run `python prepare-diarization.py` before installing this custom build. It
downloads pinned public assets, checks their exact sizes and SHA-256 hashes and
stages the isolated runtime under `local-runtime/diarization/`. The installer
copies that runtime next to the application. It includes its own ONNX Runtime
DLL in a separate subprocess, preserving Meetily's speech runtime.

Runtime/model sources and upstream instructions:

- [sherpa-onnx v2.0.4](https://github.com/k2-fsa/sherpa-onnx/releases/tag/v2.0.4)
- [Diarization models and usage](https://k2-fsa.github.io/sherpa/onnx/speaker-diarization/models.html)
- [Speaker embedding models](https://github.com/k2-fsa/sherpa-onnx/releases/tag/speaker-recongition-models)

The staged folder retains model/runtime license and source information and an
asset manifest. No voice embeddings or enrolled identity profiles are saved;
`speaker_turns.json` records only local turn times and anonymous labels.

Run `pnpm run test:local` from `frontend/` for the relevant UI regression suites.
Each runs in a separate Bun process because their native bridge mocks are shared
within a process. Native tests use `build-local.ps1 -Action Test`. The opt-in
two-voice test uses `MEETILY_TEST_DIARIZATION_WAV` pointing to synthetic
David/Zira/David speech and `MEETILY_DIARIZATION_RUNTIME` pointing to the staged
runtime. The import integration test also covers local speaker separation; with
`MEETILY_TEST_SUMMARIZE=1`, it tests native report scheduling and completion with
no meeting page open, using synthetic transcript/OCR data and the configured
TAMU Gateway key.
