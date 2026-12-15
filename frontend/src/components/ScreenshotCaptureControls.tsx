'use client';

import { useEffect, useRef, useState, type PointerEvent } from 'react';
import { listen } from '@tauri-apps/api/event';
import { Camera } from 'lucide-react';
import { Dialog, DialogContent, DialogHeader, DialogTitle, DialogDescription } from '@/components/ui/dialog';
import { screenshotService, captureSourceKey, type CaptureRegion, type CaptureSource, type CaptureStatus } from '@/services/screenshotService';

export function ScreenshotCaptureControls({ locked, recording, paused }: { locked: boolean; recording: boolean; paused: boolean }) {
  const [status, setStatus] = useState<CaptureStatus | null>(null);
  const [open, setOpen] = useState(false);
  const [sources, setSources] = useState<CaptureSource[]>([]);
  const [source, setSource] = useState<CaptureSource | null>(null);
  const [kind, setKind] = useState<'window' | 'monitor'>('window');
  const [preview, setPreview] = useState<string | null>(null);
  const [region, setRegion] = useState<CaptureRegion | null>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const request = useRef(0);
  const drag = useRef<{ x: number; y: number } | null>(null);

  useEffect(() => {
    let cancelled = false;
    let unlisten: (() => void) | undefined;
    screenshotService.status().then(value => { if (!cancelled) setStatus(value); }).catch(() => {});
    listen<CaptureStatus>('screenshot-status', event => { if (!cancelled) setStatus(event.payload); })
      .then(fn => { if (cancelled) fn(); else unlisten = fn; }).catch(() => {});
    return () => { cancelled = true; unlisten?.(); };
  }, [recording]);

  async function loadSources() {
    setBusy(true); setError(null); setPreview(null); setSource(null); setRegion(null);
    try { setSources(await screenshotService.sources()); }
    catch (e) { setError(String(e)); }
    finally { setBusy(false); }
  }

  async function choose(value: string) {
    const token = ++request.current;
    const selected = sources.find(s => captureSourceKey(s) === value) ?? null;
    setSource(selected); setPreview(null); setRegion(null); setError(null);
    if (!selected) return;
    setBusy(true);
    try {
      const image = await screenshotService.preview({ target: selected.target, region: null });
      if (request.current === token) setPreview(image);
    } catch (e) { if (request.current === token) setError(String(e)); }
    finally { if (request.current === token) setBusy(false); }
  }

  function point(event: PointerEvent<HTMLDivElement>) {
    const bounds = event.currentTarget.getBoundingClientRect();
    return { x: Math.max(0, Math.min(1, (event.clientX - bounds.left) / bounds.width)),
      y: Math.max(0, Math.min(1, (event.clientY - bounds.top) / bounds.height)) };
  }

  async function save(enabled: boolean) {
    setBusy(true); setError(null);
    try {
      await screenshotService.select(enabled && source ? { target: source.target, region } : null);
      setStatus(await screenshotService.status()); setOpen(false);
    } catch (e) { setError(String(e)); }
    finally { setBusy(false); }
  }

  return <div className="flex flex-col items-center gap-1 max-w-full">
    <button type="button" disabled={locked} onClick={() => { setOpen(true); void loadSources(); }}
      className="flex items-center gap-2 rounded-lg border border-gray-200 bg-white px-3 py-2 text-sm shadow-sm disabled:opacity-60">
      <Camera className="h-4 w-4" />
      {recording ? `${paused ? 'Paused' : status?.running ? 'Watching for slide changes' : 'Audio recording'} · ${status?.count ?? 0} screenshots`
        : status?.selection ? 'Screenshots enabled · change source' : 'Capture screenshots'}
    </button>
    {status?.warning && <p role="status" className="max-w-lg rounded bg-amber-50 px-3 py-1 text-xs text-amber-900">{status.warning}</p>}
    <Dialog open={open} onOpenChange={value => { if (!busy) { request.current++; setOpen(value); } }}>
      <DialogContent className="max-w-4xl max-h-[90vh] overflow-y-auto">
        <DialogHeader><DialogTitle>Capture meeting screenshots</DialogTitle>
          <DialogDescription>Choose a window or monitor, then optionally drag over the shared content. Screenshots start only when you click Record.</DialogDescription>
        </DialogHeader>
        <div className="flex gap-2" role="group" aria-label="Capture source type">
          {(['window', 'monitor'] as const).map(value => <button key={value} type="button" aria-pressed={kind === value} disabled={busy}
            onClick={() => { request.current++; setKind(value); setSource(null); setPreview(null); setRegion(null); setError(null); }}
            className={`rounded border px-4 py-2 text-sm ${kind === value ? 'border-blue-600 bg-blue-50 text-blue-800' : 'bg-white text-gray-700'}`}>
            {value === 'window' ? 'Window' : 'Entire monitor'}
          </button>)}
        </div>
        <div className="flex gap-2">
          <label className="flex-1 text-sm">{kind === 'window' ? 'Window' : 'Monitor'}
            <select aria-label="Capture source" value={source ? captureSourceKey(source) : ''} disabled={busy} onChange={e => void choose(e.target.value)} className="mt-1 w-full rounded border p-2">
              <option value="">{kind === 'window' ? 'Select a window' : 'Select a monitor'}</option>
              {sources.filter(s => s.target.kind === kind).map(s => <option key={captureSourceKey(s)} value={captureSourceKey(s)}>{s.app} — {s.title}</option>)}
            </select>
          </label>
          <button type="button" disabled={busy} onClick={() => void loadSources()} className="self-end rounded border px-3 py-2 text-sm">Refresh</button>
        </div>
        {busy && <p role="status" className="text-sm text-gray-600">Loading…</p>}
        {error && <p role="alert" className="text-sm text-red-700">{error}</p>}
        {preview && <>
          <div className="relative select-none touch-none overflow-hidden rounded border bg-gray-100"
            onPointerDown={e => { if (e.button !== 0) return; drag.current = point(e); setRegion(null); e.currentTarget.setPointerCapture(e.pointerId); }}
            onPointerMove={e => { if (!drag.current) return; const end = point(e); const start = drag.current;
              setRegion({ x: Math.min(start.x, end.x), y: Math.min(start.y, end.y), width: Math.abs(start.x - end.x), height: Math.abs(start.y - end.y) }); }}
            onPointerUp={() => { drag.current = null; setRegion(current => current && current.width >= 0.05 && current.height >= 0.05 ? current : null); }}
            onPointerCancel={() => { drag.current = null; setRegion(null); }}>
            {/* Native image data, never a remote image URL. */}
            {/* eslint-disable-next-line @next/next/no-img-element */}
            <img src={preview} alt="Selected capture source preview. Drag to select the shared-content region." draggable={false} className="block w-full h-auto" />
            {region && <div className="pointer-events-none absolute border-2 border-blue-500 bg-blue-400/10" style={{ left: `${region.x * 100}%`, top: `${region.y * 100}%`, width: `${region.width * 100}%`, height: `${region.height * 100}%` }} />}
          </div>
          <div className="flex items-center justify-between text-sm text-gray-600"><span>{region ? 'Selected region only' : `Entire selected ${kind}`} · no screen video saved</span>
            <button type="button" onClick={() => setRegion(null)} className="text-blue-700">Use entire {kind}</button></div>
        </>}
        <p className="text-sm text-gray-600">An initial image is saved, then screenshots follow settled content changes at least 10 seconds apart. {kind === 'window' ? 'Keep the selected window restored.' : 'Monitor capture includes everything visible on that display.'} Scientific image analysis, when enabled in Settings, sends saved screenshots and nearby transcript text to your configured gateway to select figures and crop relevant content.</p>
        <div className="sticky bottom-0 flex justify-end gap-2 border-t bg-white py-3">
          <button type="button" disabled={busy} onClick={() => void save(false)} className="rounded border px-4 py-2 text-sm">Audio only</button>
          <button type="button" disabled={busy || !source || !preview} onClick={() => void save(true)} className="rounded bg-blue-600 px-4 py-2 text-sm text-white disabled:opacity-50">Use this source</button>
        </div>
      </DialogContent>
    </Dialog>
  </div>;
}
