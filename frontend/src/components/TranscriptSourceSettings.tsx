'use client';
import { useEffect, useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { Button } from './ui/button';
import { Switch } from './ui/switch';
import { useRecordingState } from '@/contexts/RecordingStateContext';
export interface TranscriptSourcesConfig {
  sources: {id:string;name:string;path:string;enabled:boolean;kind:'zoom'|'custom'}[];
  auto_sync:boolean;grouping_enabled:boolean;grouping_threshold:number;
}
interface SyncResult {imported:number;existing:number;changed:number;skipped:number;warnings:string[];groups:number}
export function TranscriptSourceSettings() {
  const [config,setConfig]=useState<TranscriptSourcesConfig|null>(null);
  const [busy,setBusy]=useState(false);
  const [message,setMessage]=useState('');
  const [error,setError]=useState('');
  const {isRecording}=useRecordingState();
  useEffect(()=>{void invoke<TranscriptSourcesConfig>('transcript_source_settings').then(setConfig).catch(e=>setError(String(e)));},[]);
  const patch=(id:string,value:Partial<TranscriptSourcesConfig['sources'][number]>)=>setConfig(c=>c?{...c,sources:c.sources.map(s=>s.id===id?{...s,...value}:s)}:c);
  async function browse(id:string) {try{const path=await invoke<string|null>('select_transcript_source_folder');if(path)patch(id,{path});}catch(e){setError(String(e));}}
  async function run(sync:boolean,groupOnly=false) {
    if(!config)return;
    setBusy(true);setError('');setMessage('');
    try {
      await invoke('save_transcript_source_settings',{settings:config});
      if(sync){
        const r=await invoke<SyncResult>('sync_transcript_sources',{groupOnly});
        setMessage(`${r.imported} imported · ${r.existing} already imported · ${r.groups} topic folders${r.changed?` · ${r.changed} changed source files kept for review`:''}${r.skipped?` · ${r.skipped} unreadable, empty, or still updating files skipped`:''}${r.warnings.length?' · '+r.warnings.join(' '):''}`);
      } else setMessage('Transcript sources and grouping preferences saved.');
    }catch(e){setError(String(e));}finally{setBusy(false);}
  }
  return <section className="space-y-4 rounded-lg border border-gray-200 bg-white p-6 shadow-sm" aria-label="Transcript sources and conversation folders">
    <div><h3 className="text-lg font-semibold text-gray-900">Transcript sources and conversation folders</h3><p className="text-sm text-gray-600">Import saved transcripts from Zoom or another local folder. Original files stay in place; importing and topic grouping run locally.</p></div>
    {!config&&!error&&<p role="status">Loading sources…</p>}
    {config&&<>
      {config.sources.map(s=><div key={s.id} className="space-y-2 rounded-md border p-3">
        <div className="flex items-center justify-between gap-3"><label htmlFor={`source-${s.id}`} className="font-medium">{s.name}</label><Switch aria-label={`Enable ${s.name}`} checked={s.enabled} disabled={busy} onCheckedChange={enabled=>patch(s.id,{enabled})}/></div>
        <div className="flex gap-2"><input id={`source-${s.id}`} className="min-w-0 flex-1 rounded border bg-transparent p-2 text-sm" value={s.path} disabled={busy} onChange={e=>patch(s.id,{path:e.target.value})} placeholder="Choose a transcript folder"/><Button variant="outline" disabled={busy} onClick={()=>void browse(s.id)}>Browse</Button></div>
        <p className="text-xs text-gray-500">{s.kind==='zoom'?'Includes saved closed captions, transcript TXT, VTT, and SRT; skips Zoom chat and other text files.':'Imports TXT, VTT, and SRT files, including subfolders. Select a folder containing transcripts only.'}</p>
      </div>)}
      <label className="flex items-center justify-between gap-3 text-sm">Sync new transcript files on startup and every five minutes while Meetily is open<Switch aria-label="Automatic transcript sync" checked={config.auto_sync} disabled={busy} onCheckedChange={auto_sync=>setConfig({...config,auto_sync})}/></label>
      <label className="flex items-center justify-between gap-3 text-sm">Group related conversations into topic folders<Switch aria-label="Automatic conversation grouping" checked={config.grouping_enabled} disabled={busy} onCheckedChange={grouping_enabled=>setConfig({...config,grouping_enabled})}/></label>
      <label className="flex items-center gap-3 text-sm">Topic match<select aria-label="Topic match strictness" className="rounded border bg-transparent p-2" disabled={busy||!config.grouping_enabled} value={config.grouping_threshold} onChange={e=>setConfig({...config,grouping_threshold:Number(e.target.value)})}><option value={0.12}>Broader groups</option><option value={0.20}>Balanced</option><option value={0.32}>Close matches</option></select></label>
      <p className="text-xs text-gray-500">Folders use shared terms in meeting titles and transcripts. They organize the sidebar without moving recordings. Already imported transcripts and summaries are preserved if a source file changes. Source sync pauses during recording; summaries are generated when you request them.</p>
      <div className="flex flex-wrap gap-2"><Button variant="outline" disabled={busy} onClick={()=>void run(false)}>Save preferences</Button><Button disabled={busy||isRecording} onClick={()=>void run(true)}>{busy?'Working…':'Save and sync now'}</Button><Button variant="outline" disabled={busy||isRecording||!config.grouping_enabled} onClick={()=>void run(true,true)}>Regroup existing meetings</Button></div>
    </>}
    {message&&<p role="status" className="text-sm text-blue-700">{message}</p>}{error&&<p role="alert" className="text-sm text-red-600">{error}</p>}
  </section>;
}
