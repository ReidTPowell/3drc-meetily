'use client';

import { useEffect, useState } from 'react';
import { Dialog, DialogContent, DialogHeader, DialogTitle, DialogDescription } from '@/components/ui/dialog';
import { screenshotService, screenshotTime, type Screenshot } from '@/services/screenshotService';

function Thumbnail({ meetingId, shot, onOpen }: { meetingId: string; shot: Screenshot; onOpen: () => void }) {
  const [image, setImage] = useState<string | null>(null);
  const [error, setError] = useState(false);
  useEffect(() => {
    let cancelled = false;
    screenshotService.image(meetingId, shot.id, true).then(value => { if (!cancelled) setImage(value); }).catch(() => { if (!cancelled) setError(true); });
    return () => { cancelled = true; };
  }, [meetingId, shot.id]);
  return <button type="button" onClick={onOpen} className="overflow-hidden rounded border bg-white text-left hover:border-blue-500 focus-visible:ring-2 focus-visible:ring-blue-500">
    {image ? /* eslint-disable-next-line @next/next/no-img-element */
      <img src={image} alt={`Meeting screenshot at ${screenshotTime(shot.timestamp)}`} className="h-24 w-full object-contain bg-gray-100" />
      : <div className="flex h-24 items-center justify-center bg-gray-100 text-xs text-gray-500">{error ? 'Preview unavailable' : 'Loading…'}</div>}
    <span className="block px-2 py-1 text-xs text-gray-700">{screenshotTime(shot.timestamp)}</span>
  </button>;
}

export function ScreenshotGallery({ meetingId, onJump }: { meetingId: string; onJump: (timestamp: number) => void }) {
  const [shots, setShots] = useState<Screenshot[]>([]);
  const [limit, setLimit] = useState(12);
  const [selected, setSelected] = useState<Screenshot | null>(null);
  const [image, setImage] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [deleting, setDeleting] = useState(false);
  useEffect(() => {
    let cancelled = false;
    setShots([]); setSelected(null); setError(null); setLimit(12);
    screenshotService.list(meetingId).then(value => { if (!cancelled) setShots(value); }).catch(e => { if (!cancelled) setError(String(e)); });
    return () => { cancelled = true; };
  }, [meetingId]);
  useEffect(() => {
    let cancelled = false;
    setImage(null);
    if (selected) screenshotService.image(meetingId, selected.id).then(value => { if (!cancelled) setImage(value); }).catch(e => { if (!cancelled) setError(String(e)); });
    return () => { cancelled = true; };
  }, [meetingId, selected]);

  async function remove() {
    if (!selected) return;
    setDeleting(true); setError(null);
    try { await screenshotService.delete(meetingId, selected.id); setShots(current => current.filter(s => s.id !== selected.id)); setSelected(null); }
    catch (e) { setError(String(e)); }
    finally { setDeleting(false); }
  }

  if (!shots.length && !error) return null;
  return <section aria-label="Meeting screenshots" className="shrink-0 border-b bg-gray-50 px-4 py-3">
    {error && <p role="alert" className="mb-2 text-sm text-red-700">{error}</p>}
    <details>
      <summary className="cursor-pointer text-sm font-medium text-gray-800">Screenshots ({shots.length})</summary>
      <div className="mt-3 grid max-h-64 grid-cols-2 gap-2 overflow-y-auto">
        {shots.slice(0, limit).map(shot => <Thumbnail key={shot.id} meetingId={meetingId} shot={shot} onOpen={() => { setError(null); setSelected(shot); }} />)}
      </div>
      {limit < shots.length && <button type="button" onClick={() => setLimit(current => current + 12)} className="mt-2 text-sm text-blue-700">Load more screenshots</button>}
    </details>
    <Dialog open={!!selected} onOpenChange={value => { if (!value && !deleting) setSelected(null); }}>
      <DialogContent className="max-w-5xl max-h-[92vh] overflow-y-auto">
        <DialogHeader><DialogTitle>Screenshot · {screenshotTime(selected?.timestamp ?? 0)}</DialogTitle>
          <DialogDescription>Captured from your selected meeting window. Timestamp matches the transcript clock.</DialogDescription></DialogHeader>
        {error && <p role="alert" className="text-sm text-red-700">{error}</p>}
        {image ? /* eslint-disable-next-line @next/next/no-img-element */
          <img src={image} alt={`Full screenshot at ${screenshotTime(selected?.timestamp ?? 0)}`} className="max-h-[65vh] w-full object-contain" />
          : <p role="status" className="text-sm text-gray-500">Loading screenshot…</p>}
        <div className="flex justify-between gap-2">
          <button type="button" disabled={deleting} onClick={() => void remove()} className="rounded border px-3 py-2 text-sm text-red-700">{deleting ? 'Deleting…' : 'Delete screenshot'}</button>
          <button type="button" disabled={!selected || deleting} onClick={() => { if (selected) onJump(selected.timestamp); setSelected(null); }} className="rounded bg-blue-600 px-3 py-2 text-sm text-white">Show transcript here</button>
        </div>
      </DialogContent>
    </Dialog>
  </section>;
}
