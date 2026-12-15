import React from 'react';
import { afterAll, afterEach, expect, mock, test } from 'bun:test';
import { act, create, type ReactTestRenderer } from 'react-test-renderer';
const original = { ...await import('@tauri-apps/api/core') };
const invoke = mock(async (command: string, _: any) => {
  if (command === 'list_meeting_speakers') return ['Speaker 1','Speaker 2'];
  if (command === 'speaker_status') return { running:false, meeting_id:null, progress:0, error:null };
});
mock.module('@tauri-apps/api/core', () => ({...original, invoke}));
afterAll(() => mock.module('@tauri-apps/api/core', () => original));
const { SpeakerControls } = await import('../../src/components/MeetingDetails/SpeakerControls');
let renderer: ReactTestRenderer;
afterEach(async () => { await act(async () => renderer?.unmount()); invoke.mockClear(); });
const render = async () => { await act(async () => { renderer = create(<SpeakerControls meetingId="one" onChange={async () => {}} />); }); };

test('shows separate voice labels and saves a name for the intended meeting', async () => {
  await render();
  const name = renderer.root.findByProps({'aria-label':'Name for Speaker 1'});
  await act(async () => name.props.onChange({target:{value:'Maya'}}));
  await act(async () => renderer.root.findAllByType('button').find(button => button.props.children === 'Save name')!.props.onClick());
  expect(invoke).toHaveBeenCalledWith('rename_meeting_speaker',{meetingId:'one',oldName:'Speaker 1',newName:'Maya'});
});
test('starts local analysis with the optional speaker count', async () => {
  await render();
  await act(async () => renderer.root.findByProps({'aria-label':'Expected number of speakers'}).props.onChange({target:{value:'2'}}));
  await act(async () => renderer.root.findAllByType('button').find(button => button.props.children === 'Re-analyze voices (resets labels)')!.props.onClick());
  expect(invoke).toHaveBeenCalledWith('start_speaker_separation',{meetingId:'one',expected:2});
});
