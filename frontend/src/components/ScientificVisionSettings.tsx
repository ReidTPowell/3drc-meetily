'use client';
import { useEffect, useState } from 'react';
import { invoke } from '@tauri-apps/api/core';

interface Settings { enabled: boolean; model: string; approved_endpoint: string }
export function ScientificVisionSettings() {
  const [settings, setSettings] = useState<Settings | null>(null);
  const [busy, setBusy] = useState(false);
  const [message, setMessage] = useState('');
  const [error, setError] = useState('');
  useEffect(() => { let live=true; invoke<Settings>('scientific_vision_settings').then(value=>{if(live)setSettings(value);}).catch(()=>{if(live)setError('Image analysis is available in the updated Meetily Screenshots app.');}); return()=>{live=false;}; },[]);
  async function save(test=false) {
    if(!settings)return;
    setBusy(true);setError('');setMessage('');
    try {
      setSettings(await invoke<Settings>('scientific_save_vision_settings',{settings}));
      setMessage(test ? await invoke<string>('scientific_test_vision') : 'Image analysis settings saved.');
    } catch(e){setError(String(e));}finally{setBusy(false);}
  }
  return <section className="rounded-lg border bg-card p-6 shadow-sm" aria-labelledby="scientific-images-heading">
    <h3 id="scientific-images-heading" className="mb-2 text-lg font-semibold">Scientific images</h3>
    <p className="mb-4 text-sm text-muted-foreground">Let a vision model assess screenshots, select relevant figures, crop them with scientific context, and reconcile clearly readable terminology with the transcript. Originals are retained.</p>
    {settings && <div className="space-y-4">
      <label className="flex items-center gap-3 text-sm"><input type="checkbox" checked={settings.enabled} disabled={busy} onChange={e=>setSettings({...settings,enabled:e.target.checked})}/>Interpret images when generating scientific reports</label>
      <label className="block text-sm">Vision model ID<input aria-label="Vision model ID" value={settings.model} disabled={busy} onChange={e=>setSettings({...settings,model:e.target.value})} className="mt-1 block w-full rounded-md border bg-background px-3 py-2"/></label>
      <p className="text-sm text-muted-foreground">Uses the endpoint and credentials saved for your Custom summary provider. Screenshots and nearby transcript text are sent there when enabled. The same vision model writes scientific reports, with a minimum output budget of 16,384 tokens.</p>
      {settings.approved_endpoint && <p className="break-all text-xs text-muted-foreground">Saved image destination: {settings.approved_endpoint}</p>}
      <div className="flex gap-2"><button type="button" disabled={busy || !settings.model.trim()} onClick={()=>void save()} className="rounded-md bg-blue-600 px-4 py-2 text-sm text-white disabled:opacity-50">{busy?'Working…':'Save image settings'}</button><button type="button" disabled={busy || !settings.model.trim()} onClick={()=>void save(true)} className="rounded-md border px-4 py-2 text-sm disabled:opacity-50">Save and test with a synthetic image</button></div>
    </div>}
    {error && <p role="alert" className="mt-3 text-sm text-red-700">{error}</p>}
    {message && <p role="status" className="mt-3 text-sm text-green-700">{message}</p>}
  </section>;
}
