# Scientific Research and Experimental Planning

The updated build supports actual vision interpretation, automatic figure
selection and cropping, slide-grounded terminology corrections, and persistent
Light/Dark/System appearance. See [Vision reports](VISION-REPORTS.md) for the
current setup and behavior. The OCR-only description below applies when vision
analysis is disabled.

This template is tailored to your own research meetings. It works with the
existing local Meetily screenshot/report extension. The template has been
installed as a user override at `%APPDATA%\Meetily\templates\scientific_review.json`.
The matching source is `frontend/src-tauri/templates/scientific_review.json`.

## What the report contains

The existing nine report sections are preserved so that crop placement and
illustrated exports continue to work:

1. Executive Summary: research question, findings, uncertainty, decisions and next steps.
2. Meeting Record: project, participants when identified, materials and dataset versions.
3. Scientific Evidence and Assessment: findings F001 etc., methods, controls,
   quantitative results, limitations and source citations.
4. Discussion Minutes: the scientific reasoning, alternatives and unresolved disagreements.
5. Key Decisions: decisions D001 etc., rationale, conditions and approval status.
6. Action Items: actions A001 etc., deliverables, owners, dates and dependencies.
7. Risks, Uncertainties, and Open Questions: questions Q001 etc.; missing design
   details are separately labeled as documentation gaps.
8. Follow-Up and Next Review: experimental plans E001 etc., plus review deliverables.
9. Supporting Screen Crops: source images and coverage information.

Each experiment card records the question, status, system or dataset,
intervention, comparator, controls, conditions, independent samples, technical
replicates, readout, analysis, discriminating outcome, decision threshold,
dependencies, owner, timing and source. Unstated fields remain unstated. Proposed
experiments remain distinct from approved work. IDs identify entries within a
report; they are not persistent project-management IDs.

## Use it

1. Finish any current recording and save any summary edits. Fully quit the
   standard Meetily app from its tray menu, then open **Meetily Screenshots**
   from the desktop. The standard and custom apps share meeting data and should
   not run together. The original installed app does not implement the local
   screenshot/report extension.
2. Before recording, choose **Capture screenshots**, select the meeting window,
   and drag over the shared-slide area in the preview. Choose **Use this source**.
   This one-time region selection excludes participant tiles and chat. It must
   be selected again for each recording.
3. Click **Record**. Meetily automatically crops each captured image to that
   region, saves the initial slide and subsequent settled visual changes, and
   associates images with recording timestamps. It waits for one second of
   stability and at least ten seconds between saved images. Keep the selected
   window restored and the slide layout consistent.
4. Stop, open the saved meeting, and choose **Scientific Research and Experimental
   Planning** from **Template**. Generate the summary using the existing provider.
   If the new name does not appear, fully quit and reopen the app.
5. Review the evidence, crop references and experimental commitments. Save edits,
   then use **Export illustrated report** to create a self-contained HTML file.
   Open it in a browser and print to PDF if desired.

Example context for the meeting's optional context box:

> Objective: review the current results and decide which experiments are ready
> to run. Keep proposed ideas separate from agreed tasks. Use the project and
> sample identifiers exactly as stated. Highlight missing design details without
> inventing them.

## How screenshots enrich the summary

Selected window -> slide-region crop -> settled-change detection -> timestamped
PNG -> local Windows OCR -> transcript and extracted-text summary -> embedded
source images in the report.

With vision analysis disabled, the system crops the area you select. It does not automatically locate
slide boundaries or split individual panels, graphs or microscopy images into
separate crops. Changing the shared-window layout may require selecting a new
region for the next recording.

Up to 40 time-spaced crops contribute OCR text, with up to 2,000 characters per
crop. Up to 12 distinct model-linked crops can be illustrated. Original images
remain in the meeting gallery. If the model supplies no valid crop references,
the report uses up to six representative appendix images and says they were not
linked to a claim by the model.

Images remain local. Transcript and OCR text go to the configured summary
provider, which may be external. The model does not see image pixels. Therefore
this workflow can preserve figures for your review and use legible slide text,
but it cannot independently read a graph's trend or assess a microscopy result.
Check numbers, symbols, units, sample sizes and source disagreements against
the original images. A vision-capable model would be a separate extension.

## Current connection prerequisite

The earlier HTML response showed an organizational sign-in page. The gateway was
reachable during the subsequent vision probe, and GPT-4.1 correctly interpreted
a synthetic image. If sign-in expires again, restore organizational gateway
access before regenerating reports. Installing a template does not fix gateway
authentication.

See [Scientific reports](SCIENTIFIC-REPORTS.md) for the existing image rendering,
OCR cache and export behavior, and [Screenshot capture](SCREENSHOTS.md) for
capture controls and limitations.
