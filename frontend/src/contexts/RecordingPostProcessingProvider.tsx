'use client';

import React, { useEffect, useRef, useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { Loader2 } from 'lucide-react';
import { useRouter } from 'next/navigation';
import { toast } from 'sonner';
import { useSidebar } from '@/components/Sidebar/SidebarProvider';
import { useConfig } from '@/contexts/ConfigContext';
import { indexedDBService } from '@/services/indexedDBService';
import { applyPinnedSummaryLanguageToMeeting } from '@/lib/summary-language-preferences';
import { resolveSummaryLanguage } from '@/hooks/meeting-details/useSummaryGeneration';
import type { Transcript } from '@/types';

interface FinalizedMeeting {
  session_id: string;
  title: string;
  meeting_id: string | null;
  warning: boolean;
}

export function RecordingPostProcessingProvider({ children }: { children: React.ReactNode }) {
  const [pending, setPending] = useState(0);
  const [summaries, setSummaries] = useState(0);
  const { refetchMeetings, setIsMeetingActive } = useSidebar();
  const { isAutoSummary } = useConfig();
  const router = useRouter();

  const finish = useRef(async (_job: FinalizedMeeting) => {});
  finish.current = async job => {
    const meetingId = job.meeting_id;
    if (!meetingId) {
      toast.error(`Could not save ${job.title} to the meeting library`);
      return;
    }
    if (job.warning) toast.warning(`Check the audio and transcript for ${job.title}`);
    await indexedDBService.markMeetingSaved(job.session_id).catch(() => {
      toast.warning('Could not update the transcript recovery record');
    });
    await refetchMeetings();
    toast.success(`Saved ${job.title}`, { action: {
      label: 'View meeting', onClick: () => router.push(`/meeting-details?id=${meetingId}`),
    } });
    setSummaries(n => n + 1);
    try {
      const { transcripts } = await invoke<{ transcripts: Transcript[] }>('api_get_meeting', { meetingId });
      await applyPinnedSummaryLanguageToMeeting(meetingId);
      const texts = transcripts.map(t => t.text);
      const language = await resolveSummaryLanguage(meetingId, texts);
      if (!isAutoSummary || !texts.length) return;
      const config = await invoke<{ provider: string; model: string } | null>('api_get_model_config');
      if (!config?.model) return;
      const { process_id } = await invoke<{ process_id: string }>('api_process_transcript', {
        meetingId, text: transcripts.map(t => `${t.timestamp} ${t.text}`).join('\n'),
        model: config.provider, modelName: config.model, chunkSize: 40000, overlap: 1000,
        customPrompt: '', templateId: 'scientific_review', summaryLanguage: language,
      });
      for (;;) {
        await new Promise(resolve => setTimeout(resolve, 3000));
        const result = await invoke<{status: string; start: string}>('api_get_summary', { meetingId });
        if (result.start !== process_id || result.status === 'cancelled') return;
        if (result.status === 'completed') return;
        if (!['processing', 'pending'].includes(result.status)) throw new Error('Summary failed');
      }
    } catch {
      toast.warning(`Could not finish summary processing for ${job.title}`);
    } finally {
      setSummaries(n => n - 1);
    }
  };

  useEffect(() => {
    let active = true;
    const refresh = async () => {
      const count = await invoke<number>('pending_meeting_finalizations');
      if (active) setPending(count);
    };
    const update = () => { void refresh().catch(console.error); };
    const stopped = listen('recording-stopped', () => {
      setIsMeetingActive(false);
      update();
    });
    const finalized = listen<FinalizedMeeting>('meeting-finalized', ({ payload }) => {
      void finish.current(payload).catch(console.error);
      update();
    });
    update();
    const timer = setInterval(update, 2000);
    return () => {
      active = false;
      clearInterval(timer);
      void stopped.then(unlisten => unlisten());
      void finalized.then(unlisten => unlisten());
    };
  }, [setIsMeetingActive]);

  const count = pending + summaries;
  return <>{children}{count > 0 && (
    <div role="status" className="fixed bottom-4 right-4 z-40 flex pointer-events-none items-center gap-2 rounded-full border bg-background px-3 py-2 text-sm shadow">
      <Loader2 className="h-4 w-4 animate-spin" aria-hidden />
      Processing {count} {count === 1 ? 'meeting' : 'meetings'}
    </div>
  )}</>;
}
