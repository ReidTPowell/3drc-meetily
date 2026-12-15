import React from 'react';
import { afterAll, afterEach, expect, mock, test } from 'bun:test';
import { act, create, type ReactTestRenderer } from 'react-test-renderer';
const originals = await Promise.all(['@tauri-apps/api/core', '../../src/components/ui/dialog'].map(async path => [path, { ...await import(path) }] as const));
afterAll(() => { for (const [path, exports] of originals) mock.module(path, () => exports); });
const shots = [{ id: 'one', filename: 'one.png', timestamp: 12.5, width: 1280, height: 720 },
  { id: 'two', filename: 'two.png', timestamp: 60, width: 1280, height: 720 }];
const invoke = mock(async (command: string) => {
  if (command === 'screenshot_list') return shots;
  if (command === 'screenshot_image') return 'data:image/png;base64,test';
  if (command === 'screenshot_delete') return;
  throw new Error(`Unexpected command: ${command}`);
});
mock.module('@tauri-apps/api/core', () => ({ invoke }));
const Container = ({ children }: any) => <div>{children}</div>;
mock.module('../../src/components/ui/dialog', () => ({
  Dialog: ({ open, children }: any) => open ? <div>{children}</div> : null,
  DialogContent: Container, DialogHeader: Container, DialogTitle: Container, DialogDescription: Container,
}));
const { ScreenshotGallery } = await import('../../src/components/MeetingDetails/ScreenshotGallery');
let renderer: ReactTestRenderer | undefined;
afterEach(async () => { if (renderer) await act(async () => renderer!.unmount()); invoke.mockClear(); });

test('loads meeting-scoped images and links screenshot time to the transcript', async () => {
  const jump = mock(() => {});
  await act(async () => { renderer = create(<ScreenshotGallery meetingId="meeting-one" onJump={jump} />); });
  expect(invoke).toHaveBeenCalledWith('screenshot_list', { meetingId: 'meeting-one' });
  await act(async () => { renderer!.root.findAllByType('button')[0].props.onClick(); });
  expect(invoke).toHaveBeenCalledWith('screenshot_image', { meetingId: 'meeting-one', screenshotId: 'one', thumbnail: false });
  const button = renderer!.root.findAllByType('button').find(b => b.props.children === 'Show transcript here')!;
  await act(async () => { button.props.onClick(); });
  expect(jump).toHaveBeenCalledWith(12.5);
});

test('deletes only the selected screenshot and updates the gallery', async () => {
  await act(async () => { renderer = create(<ScreenshotGallery meetingId="meeting-one" onJump={() => {}} />); });
  await act(async () => { renderer!.root.findAllByType('button')[1].props.onClick(); });
  const button = renderer!.root.findAllByType('button').find(b => b.props.children === 'Delete screenshot')!;
  await act(async () => { button.props.onClick(); });
  expect(invoke).toHaveBeenCalledWith('screenshot_delete', { meetingId: 'meeting-one', screenshotId: 'two' });
  expect(renderer!.root.findAllByType('img').length).toBe(1);
});
