import { afterAll, expect, mock, test } from 'bun:test';
import { GlobalRegistrator } from '@happy-dom/global-registrator';

GlobalRegistrator.register({ url: 'http://tauri.localhost', settings: {
  disableJavaScriptEvaluation: true, disableCSSFileLoading: true, disableJavaScriptFileLoading: true,
} });
const original = { ...await import('@tauri-apps/api/core') };
const invoke = mock(async (_: string, args: any) => {
  if (args.screenshotId.endsWith('9999')) throw new Error('Deleted crop');
  return 'data:image/png;base64,iVBORw0KGgo=';
});
mock.module('@tauri-apps/api/core', () => ({ ...original, invoke }));
afterAll(async () => { mock.module('@tauri-apps/api/core', () => original); await GlobalRegistrator.unregister(); });
const { parseLocalCropReference, resolveLocalCropImage, inlineReportImages, illustratedReportDocument } = await import('../../src/lib/local-crop-images');
const crop = 'meetily-crop://local/meeting-1/00000000-0000-4000-8000-000000000001';

test('local references round trip through the actual rich text parser and saved blocks', async () => {
  const { BlockNoteEditor } = await import('@blocknote/core');
  const editor = BlockNoteEditor.create({ resolveFileUrl: resolveLocalCropImage });
  const markdown = `# Scientific review\n\n## 01. Executive Summary\n\nResults remain provisional.\n\n| Owner | Action |\n| --- | --- |\n| Maya | Validate assay |\n\n![Crop S001](${crop})`;
  const blocks = await editor.tryParseMarkdownToBlocks(markdown);
  expect(blocks.some(block => block.type === 'table')).toBe(true);
  const image = blocks.find(block => block.type === 'image');
  expect(image?.props.url).toBe(crop);
  const saved = JSON.parse(JSON.stringify(blocks));
  expect(saved.find((block: any) => block.type === 'image').props.url).toBe(crop);
  const html = await inlineReportImages(await editor.blocksToHTMLLossy(saved));
  expect(html).toContain('data:image/png;base64,');
  expect(html).not.toContain('meetily-crop://');
  expect(html).toContain('<table');
});

test('export embeds local images, removes active content and never retains remote images', async () => {
  const html = await inlineReportImages(`<h2>Evidence</h2><img src="${crop}" alt="S001"><img src="https://example.org/tracker.png"><script>bad()</script><a href="javascript:bad()" onclick="bad()">Source</a>`);
  expect(html).toContain('data:image/png;base64,');
  expect(html).not.toContain('example.org');
  expect(html).not.toContain('<script');
  expect(html).not.toContain('onclick');
  expect(html).not.toContain('javascript:');
  expect(illustratedReportDocument(html)).toContain('<!doctype html>');
});

test('deleted crops display and export as explicit placeholders', async () => {
  const deleted = crop.slice(0,-4) + '9999';
  expect(await resolveLocalCropImage(deleted)).toContain('data:image/svg+xml');
  const html = await inlineReportImages(`<img src="${deleted}" alt="S001">`);
  expect(html).toContain('Image unavailable: S001');
});

test('rejects malformed local image IDs and preserves meeting identity', () => {
  expect(parseLocalCropReference(crop)?.meetingId).toBe('meeting-1');
  expect(parseLocalCropReference('https://example.org')).toBeNull();
  expect(() => parseLocalCropReference('meetily-crop://local/../../private.png')).toThrow();
});

test('model-selected regions survive saving and export with exact crop coordinates',async()=>{
  const selected=crop+'?x=0.1&y=0.2&w=0.7&h=0.6';
  expect(parseLocalCropReference(selected)?.region).toEqual({x:0.1,y:0.2,width:0.7,height:0.6});
  const { BlockNoteEditor }=await import('@blocknote/core');
  const editor=BlockNoteEditor.create();
  const blocks=await editor.tryParseMarkdownToBlocks(`![Selected figure](${selected})`);
  expect(blocks.find(block=>block.type==='image')?.props.url).toBe(selected);
  const html=await inlineReportImages(await editor.blocksToHTMLLossy(blocks));
  expect(html).toContain('data:image/png;base64,');
  expect(invoke).toHaveBeenCalledWith('screenshot_crop_image',{meetingId:'meeting-1',screenshotId:'00000000-0000-4000-8000-000000000001',region:{x:0.1,y:0.2,width:0.7,height:0.6}});
  for(const query of ['?x=0&y=0&w=2&h=1','?x=0&y=0&w=0.5','?x=NaN&y=0&w=1&h=1','?x=0&y=0&w=1&h=1&file=private'])expect(()=>parseLocalCropReference(crop+query)).toThrow();
});
