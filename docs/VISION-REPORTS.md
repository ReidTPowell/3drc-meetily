# Scientific reports with image interpretation

This local Meetily build uses a vision model through the configured Custom
gateway to interpret saved screenshot pixels. It selects relevant scientific
figures, chooses crops where useful, and reconciles readable slide terminology
with nearby transcript segments. The research template preserves detailed
scientific explanations as well as decisions and experimental plans.

## Set up and use

1. Open the **Meetily Screenshots** desktop shortcut after fully quitting the
   standard Meetily application. They share the same meeting database.
2. Open **Settings > General**. Under **Appearance**, choose **Light**, **Dark**
   or **System**. System follows changes to the Windows appearance. The choice
   persists across app restarts and also applies to the editable report.
3. Under **Scientific images**, enable image interpretation and enter a
   vision-capable gateway model ID. GPT-4.1 was verified with a synthetic image
   through the configured TAMU gateway during development. **Save and test with
   a synthetic image** checks the saved destination and model without using
   meeting content. The existing Custom provider's endpoint and credentials are
   reused; they are not copied into the vision settings file.
4. Before recording, select the meeting window using **Capture screenshots**.
   You may select the overall shared-slide area to exclude unrelated UI; the
   model can make a tighter figure crop later. Start and stop recording normally.
   Imported videos can supply screenshots through the existing import workflow.
5. In a saved meeting, choose **Scientific Research and Experimental Planning**
   and generate its report. Image review starts at summary generation, with
   progress shown above the transcript. The source gallery remains available.
6. Review any **slide-grounded terminology corrections** above the transcript.
   Toggle the checkbox to compare corrected and original wording. Expand the
   correction register to open its source image. Copy uses the selected view.
7. Review the report, save edits and choose **Export illustrated report** for a
   portable HTML document containing the selected figure crops. Print that HTML
   from a browser to save a PDF.

## What the model does

Each distinct saved image is assessed against nearby transcript segments, with
exact duplicate image files reviewed once. No arbitrary time sampling is used
in vision mode. The model returns whether to keep the image, its relevance,
caption, direct visual observations, tentative interpretation, limitations, and
optional crop coordinates. Participant galleries, blank screens and unrelated
content should be rejected. When more than twelve relevant figures remain, a
second model pass curates the set against the full transcript, balancing all
research projects, late topics and non-redundant scientific comparisons. Up to
twelve figures are then presented in recording order.

The gateway receives a proportional preview with a maximum dimension of 1,600
pixels. After figure selection, local pixel analysis isolates a large bright slide canvas when available. A dedicated framing pass then locates the slide or
document content, then the relevant scientific panels within it. A labeled
coordinate guide helps the model measure the bounds. Uniform outer margins are
trimmed using the pixels; neither the guide nor its markings enter the report.
The model compares the actual proposed crop and content frame with the original
to check axes, legends, units, scale bars and needed comparison panels. A small
label guard is proportional to the panel size and bounded to the content canvas. When a tight crop is uncertain, the
fallback is the content frame, excluding desktop UI and letterboxing. Invalid
crop responses stop generation so the previous report remains available.
Vision requests require JSON-object responses. Crops are rendered from the full-resolution source;
the original screenshot is never overwritten. Figures are placed beside the
relevant scientific discussion, with a source register and coverage statement.
If the report supplies no placement markers, only vision-selected figures may
appear in its appendix; rejected screenshots are not used as decoration.

The vision model also writes scientific reports through the Custom provider.
The report output budget is at least 16,384 tokens. Other templates keep their
configured text-summary model. The scientific template emphasizes topic-level
scientific narratives, not a dense collection of empty tables: question,
evidence, mechanism, alternatives, uncertainty and the next discriminating test.
Truncated responses and reports missing required sections are rejected, retaining
the previous saved report.

## Terminology correction

A proposed correction must refer to a specific nearby transcript segment and an
exact, unique source phrase. The replacement must be present in the image
label reported by the vision model, with confidence of at least 0.95. Conflicting
corrections are discarded. Automatic changes are limited to short phrases;
numeric sequences and negation must remain unchanged. Pure case, punctuation,
Greek-letter formatting, and simple singular/plural changes are excluded.
The process does not rewrite scientific statements or change speaker assignments.

These are model-proposed corrections supported by an image, not a new acoustic
transcription or a guarantee of correctness. The original database transcript
is retained. A separate correction record drives the corrected display and
scientific synthesis. The report discloses the original phrase, replacement,
visible label and source capture time. Editing or retranscribing the original
invalidates stale correction overlays. Deleting a source image invalidates its
corrections; regenerate to refresh saved reports.

## Storage, access and limits

- Settings: the app data directory's `scientific-vision.json`; no API key is
  stored in this file. Re-saving is required if the Custom gateway URL changes.
- Analysis cache: `<meeting>/screenshots/vision/<screenshot UUID>.json`, keyed
  to image content, transcript content, gateway, model and analysis version.
- Figure framing cache: `screenshots/vision/<screenshot UUID>.crop.json`, keyed
  separately to image content, caption/evidence, gateway, model and crop version.
  Updating crop behavior reuses the existing image assessments.
- Correction overlay: `screenshots/vision/transcript-corrections.json`.
- Raw screenshots and audio remain in the original meeting folder. Selected
  crop coordinates are stored with local image references; exports embed pixels.

When enabled, saved screenshot pixels and nearby transcript text leave this PC
for the configured gateway during report generation. Recording itself does not
call a vision model. The model may still misread small labels, diagrams or
ambiguous terminology. Check its interpretations and important scientific
quantities against the original figures. Cropping is automatic within the
capture source selected by the user; the system does not switch to another
window or display.

Image review can take time and use gateway quota. It can be cancelled using the
summary stop control. Cached assessments are reused when source content and
analysis settings match. All screenshots remain in the gallery even when the
model excludes them from a report. No original meeting content is deleted by
image selection or terminology correction.
