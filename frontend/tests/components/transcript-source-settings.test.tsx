import React from 'react';
import {afterEach,expect,mock,test} from 'bun:test';
import {act,create,type ReactTestRenderer} from 'react-test-renderer';
let recording=false;
const config={sources:[{id:'zoom',name:'Zoom transcripts',kind:'zoom',enabled:true,path:'C:\\Example\\Zoom'}],auto_sync:true,grouping_enabled:true,grouping_threshold:0.2};
const invoke=mock(async(command:string,_?:unknown)=>command==='transcript_source_settings'?structuredClone(config):command==='select_transcript_source_folder'?'D:\\Meeting transcripts':command==='sync_transcript_sources'?{imported:2,existing:1,changed:0,skipped:0,warnings:[],groups:1}:undefined);
mock.module('@tauri-apps/api/core',()=>({invoke}));
mock.module('../../src/contexts/RecordingStateContext',()=>({useRecordingState:()=>({isRecording:recording})}));
const {TranscriptSourceSettings}=await import('../../src/components/TranscriptSourceSettings');
let renderer:ReactTestRenderer;
afterEach(async()=>{await act(async()=>renderer?.unmount());invoke.mockClear();recording=false;});
async function render(){await act(async()=>{renderer=create(<TranscriptSourceSettings/>);});}
async function click(text:string){await act(async()=>{await renderer.root.findAllByType('button').find(b=>b.props.children===text)!.props.onClick();});}
test('an editable alternative path is saved before source sync and grouping can run separately',async()=>{
  await render();await click('Browse');
  expect(renderer.root.findByProps({id:'source-zoom'}).props.value).toBe('D:\\Meeting transcripts');
  await click('Save and sync now');
  const save=invoke.mock.calls.find(c=>c[0]==='save_transcript_source_settings')!;
  expect((save[1] as any).settings.sources[0].path).toBe('D:\\Meeting transcripts');
  expect(invoke).toHaveBeenCalledWith('sync_transcript_sources',{groupOnly:false});
  await click('Regroup existing meetings');
  expect(invoke).toHaveBeenCalledWith('sync_transcript_sources',{groupOnly:true});
});
test('source import and regroup controls are disabled while recording',async()=>{
  recording=true;await render();
  expect(renderer.root.findAllByType('button').find(b=>b.props.children==='Save and sync now')!.props.disabled).toBe(true);
  expect(renderer.root.findAllByType('button').find(b=>b.props.children==='Regroup existing meetings')!.props.disabled).toBe(true);
});
