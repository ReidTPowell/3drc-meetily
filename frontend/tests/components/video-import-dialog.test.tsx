import React from 'react';
import { afterAll, afterEach, expect, mock, test } from 'bun:test';
import { act, create, type ReactTestRenderer } from 'react-test-renderer';
const paths = ['next/navigation', '../../src/contexts/ConfigContext', '../../src/components/Sidebar/SidebarProvider',
  '../../src/hooks/useImportAudio', '../../src/hooks/useTranscriptionModels', '../../src/components/ui/dialog'];
const originals = await Promise.all(paths.map(async path => [path, { ...await import(path) }] as const));
afterAll(() => { for (const [path, exports] of originals) mock.module(path, () => exports); });
const push = mock(() => {}), startImport = mock(async (..._: any[]) => {});
let hasVideo = true, processing = false, completion: any;
const reset = mock(() => {}), cancelImport = mock(async () => {}), onOpenChange = mock(() => {});
const noop = () => {};
mock.module('next/navigation', () => ({ useRouter: () => ({ push }) }));
mock.module('../../src/contexts/ConfigContext', () => ({ useConfig: () => ({ selectedLanguage: 'auto', transcriptModelConfig: {} }) }));
mock.module('../../src/components/Sidebar/SidebarProvider', () => ({ useSidebar: () => ({ refetchMeetings: noop }) }));
mock.module('../../src/hooks/useImportAudio', () => ({ useImportAudio: (options: any) => {
  completion = options.onComplete;
  return { status: processing ? 'processing' : 'idle', fileInfo: { path: 'synthetic.mp4', filename: 'Synthetic', duration_seconds: 24, size_bytes: 1024, format: 'MP4', has_video: hasVideo },
    progress: processing ? { stage: "speakers", progress_percentage: 23, message: "Separating voices locally..." } : null, error: null, result: null, isProcessing: processing, isBusy: processing, selectFile: noop, validateFile: noop, startImport, cancelImport, reset };
} }));
mock.module('../../src/hooks/useTranscriptionModels', () => ({ useTranscriptionModels: () => ({
  availableModels: [{ provider: 'parakeet', name: 'test-model', displayName: 'Test', size_mb: 1 }],
  selectedModelKey: 'parakeet:test-model', setSelectedModelKey: noop, fetchModels: noop, resetSelection: noop, loadingModels: false,
}) }));
const Container = ({ children }: any) => <div>{children}</div>;
mock.module('../../src/components/ui/dialog', () => ({ Dialog: Container, DialogContent: Container,
  DialogDescription: Container, DialogFooter: Container, DialogHeader: Container, DialogTitle: Container }));
const { ImportAudioDialog } = await import('../../src/components/ImportAudio/ImportAudioDialog');
let renderer: ReactTestRenderer;
afterEach(async () => { await act(async () => renderer?.unmount()); startImport.mockClear(); push.mockClear(); hasVideo = true; processing = false; reset.mockClear(); cancelImport.mockClear(); onOpenChange.mockClear(); });
const render = async () => { await act(async () => { renderer = create(<ImportAudioDialog open onOpenChange={onOpenChange} />); }); };
const importButton = () => renderer.root.findAllByType('button').find(button => button.props.children?.includes?.('Import'))!;

test('video import waits for activation and explicitly requests screenshots and the report', async () => {
  await render();
  expect(startImport).not.toHaveBeenCalled();
  const checks = renderer.root.findAllByType('input').filter(input => input.props.type === 'checkbox');
  expect(checks.length).toBe(3); expect(checks.every(input => input.props.checked)).toBe(true);
  await act(async () => importButton().props.onClick());
  expect(startImport).toHaveBeenCalledWith('synthetic.mp4', 'Synthetic', null, 'test-model', 'parakeet', true, true, null, true);
  await act(async () => completion({ meeting_id: 'synthetic', segments_count: 2, screenshots_count: 2 }));
  expect(push).toHaveBeenCalledWith('/meeting-details?id=synthetic');
});

test('both screenshot extraction and report generation can be disabled', async () => {
  await render();
  for (const input of renderer.root.findAllByType('input').filter(input => input.props.type === 'checkbox')) {
    await act(async () => input.props.onChange({ target: { checked: false } }));
  }
  await act(async () => importButton().props.onClick());
  expect(startImport.mock.calls[0][5]).toBe(false);
  await act(async () => completion({ meeting_id: 'synthetic', segments_count: 2, screenshots_count: 0 }));
  expect(push).toHaveBeenCalledWith('/meeting-details?id=synthetic');
});

test('audio imports skip the video option and empty transcripts do not trigger a report', async () => {
  hasVideo = false; await render();
  expect(renderer.root.findAllByType('input').filter(input => input.props.type === 'checkbox').length).toBe(2);
  await act(async () => importButton().props.onClick());
  expect(startImport.mock.calls[0][5]).toBe(false);
  await act(async () => completion({ meeting_id: 'silent', segments_count: 0, screenshots_count: 0 }));
  expect(push).toHaveBeenCalledWith('/meeting-details?id=silent');
});


test('closing and reopening an active import keeps the job and never cancels it', async () => {
  processing = true; await render();
  expect(reset).not.toHaveBeenCalled();
  const background = renderer.root.findAllByType('button').find(button => button.props.children === 'Run in background')!;
  await act(async () => background.props.onClick());
  expect(onOpenChange).toHaveBeenCalledWith(false);
  expect(cancelImport).not.toHaveBeenCalled();
  await act(async () => renderer.update(<ImportAudioDialog open={false} onOpenChange={onOpenChange} />));
  expect(renderer.root.findAllByProps({ role: 'status' }).length).toBe(1);
  await act(async () => renderer.update(<ImportAudioDialog open onOpenChange={onOpenChange} />));
  expect(reset).not.toHaveBeenCalled();
});

test('background completion offers the meeting without navigating away', async () => {
  await render();
  await act(async () => renderer.update(<ImportAudioDialog open={false} onOpenChange={onOpenChange} />));
  await act(async () => completion({ meeting_id: 'background', segments_count: 2, screenshots_count: 2, summary_started: false }));
  expect(push).not.toHaveBeenCalled();
});
