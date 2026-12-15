import React from 'react';
import { afterAll, afterEach, expect, mock, test } from 'bun:test';
import { act, create, type ReactTestRenderer } from 'react-test-renderer';

const originals = await Promise.all(['@tauri-apps/api/core', '@tauri-apps/api/event', '../../src/components/ui/dialog'].map(async path => [path, { ...await import(path) }] as const));
afterAll(() => { for (const [path, exports] of originals) mock.module(path, () => exports); });
const selected = { target: { kind: 'window' as const, window_id: 42, process_id: 73 }, region: null };
let selection: import('../../src/services/screenshotService').CaptureSelection | null = null;
let listener: ((event: { payload: unknown }) => void) | undefined;
const invoke = mock(async (command: string, args?: any) => {
  switch (command) {
    case 'screenshot_status': return { selection, running: false, count: 0, warning: null };
    case 'screenshot_sources': return [{ target: { kind: 'window', window_id: 42, process_id: 73 }, title: 'Zoom test meeting', app: 'Zoom' }, { target: { kind: 'monitor', monitor_id: 42 }, title: 'Display 1', app: 'Display' }];
    case 'screenshot_preview': return 'data:image/png;base64,test';
    case 'screenshot_select': selection = args.selection; return;
    default: throw new Error(`Unexpected command: ${command}`);
  }
});
mock.module('@tauri-apps/api/core', () => ({ invoke }));
mock.module('@tauri-apps/api/event', () => ({ listen: async (_: string, fn: typeof listener) => { listener = fn; return () => {}; } }));
const Container = ({ children }: any) => <div>{children}</div>;
mock.module('../../src/components/ui/dialog', () => ({
  Dialog: ({ open, children }: any) => open ? <div>{children}</div> : null,
  DialogContent: Container, DialogHeader: Container, DialogTitle: Container, DialogDescription: Container,
}));
const { ScreenshotCaptureControls } = await import('../../src/components/ScreenshotCaptureControls');
let renderer: ReactTestRenderer | undefined;
afterEach(async () => { if (renderer) await act(async () => renderer!.unmount()); invoke.mockClear(); selection = null; });
function button(text: string) {
  return renderer!.root.findAllByType('button').find(b => b.children.filter(child => typeof child === 'string').join('').includes(text))!;
}

test('requires explicit source confirmation and never starts a recording', async () => {
  await act(async () => { renderer = create(<ScreenshotCaptureControls locked={false} recording={false} paused={false} />); });
  expect(invoke.mock.calls.map(call => call[0])).toEqual(['screenshot_status']);
  await act(async () => { button('Capture screenshots').props.onClick(); });
  await act(async () => { await renderer!.root.findByType('select').props.onChange({ target: { value: 'window:42' } }); });
  // Preview alone does not arm capture or start recording.
  expect(selection).toBeNull();
  await act(async () => { button('Use this source').props.onClick(); });
  expect(selection).toEqual(selected);
  expect(invoke.mock.calls.every(call => call[0].startsWith('screenshot_'))).toBe(true);
  expect(JSON.stringify(renderer!.toJSON())).toContain('Screenshots enabled');
});

test('audio-only mode clears the source explicitly', async () => {
  selection = selected;
  await act(async () => { renderer = create(<ScreenshotCaptureControls locked={false} recording={false} paused={false} />); });
  await act(async () => { button('Screenshots enabled').props.onClick(); });
  await act(async () => { button('Audio only').props.onClick(); });
  expect(selection).toBeNull();
});

test('monitor capture requires an explicit choice and does not collide with a window ID', async () => {
  await act(async () => { renderer = create(<ScreenshotCaptureControls locked={false} recording={false} paused={false} />); });
  await act(async () => { button('Capture screenshots').props.onClick(); });
  await act(async () => { button('Entire monitor').props.onClick(); });
  const options = renderer!.root.findAllByType('option').map(option => option.props.value);
  expect(options).toEqual(['', 'monitor:42']);
  expect(selection).toBeNull();
  await act(async () => { await renderer!.root.findByType('select').props.onChange({ target: { value: 'monitor:42' } }); });
  expect(selection).toBeNull();
  await act(async () => { button('Use this source').props.onClick(); });
  expect(selection).toEqual({ target: { kind: 'monitor', monitor_id: 42 }, region: null });
  expect(invoke.mock.calls.every(call => call[0].startsWith('screenshot_'))).toBe(true);
});

test('locks source selection during recording and shows capture failures without touching audio', async () => {
  await act(async () => { renderer = create(<ScreenshotCaptureControls locked recording paused={false} />); });
  expect(renderer!.root.findByType('button').props.disabled).toBe(true);
  await act(async () => { listener?.({ payload: { selection: selected, running: false, count: 2, warning: 'Window unavailable. Audio continues.' } }); });
  expect(JSON.stringify(renderer!.toJSON())).toContain('Audio continues.');
  expect(invoke.mock.calls.every(call => call[0] === 'screenshot_status')).toBe(true);
});
