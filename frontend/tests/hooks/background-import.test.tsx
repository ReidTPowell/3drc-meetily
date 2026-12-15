import React from 'react';
import { afterAll, afterEach, expect, mock, test } from 'bun:test';
import { act, create, type ReactTestRenderer } from 'react-test-renderer';
const originals = await Promise.all(['@tauri-apps/api/core','@tauri-apps/api/event','../../src/lib/analytics'].map(async path => [path,{...await import(path)}] as const));
afterAll(() => { for (const [path,exports] of originals) mock.module(path,()=>exports); });
let handlers: Record<string,(event:any)=>any> = {}, state: any, deferred = false, resolveSnapshot: (value:any)=>void;
const progress = {stage:'speakers',progress_percentage:23,message:'Separating voices locally...'};
mock.module('@tauri-apps/api/event',()=>({listen:async (name:string, callback:any) => { handlers[name]=callback; return () => {}; }}));
mock.module('@tauri-apps/api/core',()=>({invoke:async (command:string) => {
  if (command === 'get_import_status') return deferred ? new Promise(resolve => {resolveSnapshot=resolve;}) : {processing:true,progress,result:null,error:null};
}}));
mock.module('../../src/lib/analytics',()=>({default:{track:async()=>{},trackError:async()=>{}}}));
const { useImportAudio } = await import('../../src/hooks/useImportAudio');
function Harness() { state=useImportAudio(); return null; }
let renderer: ReactTestRenderer;
afterEach(async()=>{await act(async()=>renderer?.unmount());handlers={};deferred=false;});
test('recovers a running native job and waits for cancellation acknowledgement',async()=>{
  await act(async()=>{renderer=create(<Harness/>);});
  expect(state.isProcessing).toBe(true); expect(state.progress.progress_percentage).toBe(23);
  await act(async()=>state.cancelImport());
  expect(state.isProcessing).toBe(true); expect(state.progress.stage).toBe('cancelling');
  await act(async()=>handlers['import-error']({payload:{error:'Import cancelled'}}));
  expect(state.status).toBe('idle'); expect(state.error).toBe(null);
});
test('a stale recovery snapshot cannot overwrite a newer progress event',async()=>{
  deferred=true;
  await act(async()=>{renderer=create(<Harness/>);});
  await act(async()=>handlers['import-progress']({payload:{...progress,progress_percentage:50}}));
  await act(async()=>resolveSnapshot({processing:false,progress:null,result:{meeting_id:'old'},error:null}));
  expect(state.isProcessing).toBe(true); expect(state.progress.progress_percentage).toBe(50);
});
