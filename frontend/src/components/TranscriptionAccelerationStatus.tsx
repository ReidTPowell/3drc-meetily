'use client';
import { useEffect, useState } from 'react';
import { invoke } from '@tauri-apps/api/core';

type Acceleration = { modelLoaded: boolean; usingGpu: boolean; device: string | null; description: string; fallbackReason: string | null };
export function TranscriptionAccelerationStatus() {
  const [status, setStatus] = useState<Acceleration | null>(null);
  useEffect(() => {
    let active = true;
    const refresh = async () => {
      try { const value = await invoke<Acceleration>('whisper_get_acceleration_status'); if (active) setStatus(value); }
      catch { /* Keep settings usable if the engine is still starting. */ }
    };
    void refresh(); const timer = setInterval(refresh, 5000);
    return () => { active = false; clearInterval(timer); };
  }, []);
  return <div className="mb-4 rounded-md border bg-muted/30 p-3 text-sm" role="status" aria-label="Transcription acceleration">
    <p className="font-medium">{status?.modelLoaded ? (status.usingGpu ? 'Transcription: GPU' : 'Transcription: CPU') : 'Transcription: GPU preferred, with automatic CPU fallback'}</p>
    <p className="text-muted-foreground">{status?.description || 'Acceleration is checked when the Whisper model loads.'}{status?.device ? ` — ${status.device}` : ''}</p>
    {status?.fallbackReason && <p className="text-muted-foreground">{status.fallbackReason}</p>}
  </div>;
}
