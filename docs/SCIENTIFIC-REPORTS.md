# Scientific Review and Discussion reports

For actual pixel interpretation, model-selected figures and crops, terminology
corrections and appearance modes, see [Vision reports](VISION-REPORTS.md).
The local-OCR-only workflow below remains available when vision is disabled.

For the research-planning template and current usage instructions, see
[Scientific Research and Experimental Planning](RESEARCH-PLANNING.md). Its
installed user override changes the template's display name while retaining the
nine-section report structure described below.

Choose **Scientific Review and Discussion** in the summary template menu (the
default in this custom build), then generate the summary for a saved meeting.
The configured TAMU Gateway Ornith-1.5 model summarizes the transcript and text
extracted from saved screen crops by Windows OCR on this computer. No screen
images are uploaded. Recording and source selection remain manually controlled.
Meetily's existing Auto-summary preference still applies after a recording.
Saved video recordings can use the same workflow through
[retrospective video import](VIDEO-IMPORT.md).

## Standard Format v1

Every generated report has these nine sections, in this order:

1. Executive Summary
2. Meeting Record
3. Scientific Evidence and Assessment
4. Discussion Minutes
5. Key Decisions
6. Action Items
7. Risks, Uncertainties, and Open Questions
8. Follow-Up and Next Review
9. Supporting Screen Crops

The template asks for timestamped evidence, methods, controls, sample sizes,
units and uncertainty where stated; decision IDs D001, action IDs A001 and open
question IDs Q001; explicit missing owners/deadlines; and clear distinctions
between observations, hypotheses, proposed work and agreed commitments.
These are model instructions, so review scientific claims and assignments.
The renderer enforces section order and identifies empty sections explicitly.

## Images, OCR and limits

Saved crops are selected across the full meeting, including the first and last,
up to 40 crops. Each contributes at most 2,000 text characters to the model.
All original screenshots remain available in the meeting gallery. The model can
place up to 12 distinct crops next to relevant discussion. The report includes
a crop register and coverage statement. If it supplies no valid crop references,
up to six representative crops appear in the appendix, explicitly identified as
not linked to a particular claim by the model.

OCR runs when generating a scientific report, on a background worker. Results
are cached locally under `screenshots/ocr/`, keyed to each image's SHA-256.
Deleting a screenshot also deletes its cached OCR text. Existing saved reports
retain their text; a deleted image displays as unavailable. Regenerate a report
to update its evidence after changing the gallery. Other summary templates
continue to summarize the transcript without this screen evidence pipeline.

Windows OCR needs an installed OCR language pack. Failed or empty OCR is disclosed
in the report; the image stays available for direct review. The model receives
OCR text, timestamps and crop identifiers, never the pixels or local file paths.
OCR cannot establish chart trends, microscopy findings or other visual results
that were not described aloud or legibly written. Verify scientific symbols,
decimal points, units, sample sizes and statistics against the original crops.

## Editing and sharing

Reports use Meetily's editable rich text view. Click **Save** after editing.
**Copy** offers rich HTML with embedded crops when the clipboard supports it,
with plain Markdown as a fallback. **Export illustrated report** saves one HTML
file containing text, tables and the included images. Open it in a browser;
use the browser's Print command to save a PDF. Review the report before sharing.
Saved editor documents use stable local crop IDs; exports embed image data so
they can be opened away from this computer.

If the provider reports that its output token limit was reached, generation
fails visibly rather than accepting truncated minutes. Increase the provider's
maximum output tokens in settings and regenerate.

Audio capture is unchanged: use the same Windows output endpoint for Zoom and
Meetily's system audio, plus the intended microphone. No live Zoom meeting was
recorded during development validation. See [SCREENSHOTS.md](SCREENSHOTS.md).
