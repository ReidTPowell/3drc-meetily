'use client';
import { useEffect, useRef, useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { toast } from 'sonner';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';

type Job = { meeting_id: string | null; running: boolean; progress: number; error: string | null };
export function SpeakerControls({ meetingId, onChange }: { meetingId: string; onChange?: () => Promise<void> }) {
  const [names, setNames] = useState<string[]>([]);
  const [edits, setEdits] = useState<Record<string,string>>({});
  const [expected, setExpected] = useState('');
  const [job, setJob] = useState<Job | null>(null);
  const [starting, setStarting] = useState(false);
  const wasRunning = useRef(false);
  const loadNames = async () => {
    const values = await invoke<string[]>('list_meeting_speakers', { meetingId });
    setNames(values.filter(name => !['Speaker unclear', 'Multiple / unclear speakers'].includes(name)));
  };
  useEffect(() => {
    let cancelled = false;
    void loadNames().catch(() => {});
    const poll = async () => {
      try {
        const value = await invoke<Job>('speaker_status');
        if (cancelled) return;
        setJob(value);
        if (value.meeting_id === meetingId) {
          if (!value.running && wasRunning.current) {
            if (value.error) toast.warning(value.error);
            else { await loadNames(); await onChange?.(); toast.success('Local speaker labels ready'); }
          }
          wasRunning.current = value.running;
        }
      } catch { /* Retry status on the next poll. */ }
    };
    void poll(); const timer = setInterval(poll,1500);
    return () => { cancelled = true; clearInterval(timer); };
  }, [meetingId, onChange]);
  const start = async () => {
    setStarting(true);
    try {
      await invoke('start_speaker_separation', { meetingId, expected: expected ? Number(expected) : null });
      setJob({meeting_id:meetingId,running:true,progress:0,error:null}); wasRunning.current = true;
    } catch (error) { toast.error(String(error)); }
    finally { setStarting(false); }
  };
  const rename = async (oldName: string) => {
    try {
      await invoke('rename_meeting_speaker', { meetingId, oldName, newName: edits[oldName] ?? oldName });
      await loadNames(); await onChange?.(); toast.success('Speaker name saved. Regenerate the summary to use the updated name.');
    } catch (error) { toast.error(String(error)); }
  };
  return <details className="border-b border-gray-200 p-3 text-sm">
    <summary className="cursor-pointer font-medium">Speakers{names.length ? ` (${names.length})` : ''}</summary>
    <p className="my-2 text-xs text-gray-600">Voice separation runs locally. Labels are estimates; overlapping voices can remain unclear. You can leave this page while it runs.</p>
    <div className="flex flex-wrap items-center gap-2">
      <Input type="number" min={1} max={32} aria-label="Expected number of speakers" placeholder="Auto speaker count" className="w-44" value={expected} onChange={e => setExpected(e.target.value)} />
      <Button size="sm" variant="outline" onClick={start} disabled={starting || !!job?.running || (!!expected && (!Number.isInteger(Number(expected)) || Number(expected)<1 || Number(expected)>32))}>{names.length ? 'Re-analyze voices (resets labels)' : 'Separate voices'}</Button>
    </div>
    {job?.running && <div role="status" className="mt-2">{job.meeting_id === meetingId ? `Separating voices: ${job.progress}%` : 'Voice separation is running for another meeting.'}
      {job.meeting_id === meetingId && <Button size="sm" variant="ghost" onClick={() => invoke('cancel_speaker_separation')}>Cancel analysis</Button>}
    </div>}
    {names.map(name => <div key={name} className="mt-2 flex gap-2 items-center">
      <span className="min-w-20 text-xs">{name}</span><Input aria-label={`Name for ${name}`} value={edits[name] ?? name} onChange={event => setEdits(old => ({...old,[name]:event.target.value}))} maxLength={80} />
      <Button size="sm" variant="outline" onClick={() => rename(name)}>Save name</Button>
    </div>)}
  </details>;
}
