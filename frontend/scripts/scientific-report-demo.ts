// Render a synthetic gateway report with a synthetic crop, without meeting data.
import { GlobalRegistrator } from '@happy-dom/global-registrator';
import { readFile, writeFile } from 'node:fs/promises';
import path from 'node:path';

GlobalRegistrator.register({ url: 'http://tauri.localhost', settings: {
  disableJavaScriptEvaluation: true, disableCSSFileLoading: true, disableJavaScriptFileLoading: true,
} });
try {
  const { BlockNoteEditor } = await import('@blocknote/core');
  const { inlineReportImages, illustratedReportDocument } = await import('../src/lib/local-crop-images');
  const input = process.argv[2];
  const output = process.argv[3];
  if (!input || !output) throw new Error('Usage: bun scripts/scientific-report-demo.ts input.md output.html');
  const png = await readFile(path.join(import.meta.dir, '../tests/fixtures/scientific-ocr.png'));
  const markdown = (await readFile(input, 'utf8')).replace(
    /meetily-crop:\/\/local\/meeting-1\/00000000-0000-4000-8000-000000000001/g,
    `data:image/png;base64,${png.toString('base64')}`,
  );
  const editor = BlockNoteEditor.create();
  const blocks = await editor.tryParseMarkdownToBlocks(markdown);
  const html = await inlineReportImages(await editor.blocksToHTMLLossy(blocks));
  await writeFile(output, illustratedReportDocument('<p><strong>SYNTHETIC DEMONSTRATION — not a real meeting.</strong></p>' + html));
  console.log(`Saved synthetic illustrated report: ${output}`);
} finally {
  await GlobalRegistrator.unregister();
}
