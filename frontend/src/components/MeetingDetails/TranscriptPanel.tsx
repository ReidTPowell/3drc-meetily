"use client";

import { Transcript, TranscriptSegmentData } from '@/types';
import { TranscriptView } from '@/components/TranscriptView';
import { VirtualizedTranscriptView } from '@/components/VirtualizedTranscriptView';
import { TranscriptButtonGroup } from './TranscriptButtonGroup';
import { useMemo, useState } from 'react';
import { ScreenshotGallery } from './ScreenshotGallery';
import { SpeakerControls } from './SpeakerControls';
import { useSlideCorrections } from '@/hooks/useSlideCorrections';
import { correctedSegment } from '@/lib/slide-corrections';
import { screenshotService, screenshotTime } from '@/services/screenshotService';
import { invoke } from '@tauri-apps/api/core';
import { toast } from 'sonner';
import { Dialog, DialogContent, DialogHeader, DialogTitle } from '@/components/ui/dialog';

interface TranscriptPanelProps {
  transcripts: Transcript[];
  customPrompt: string;
  onPromptChange: (value: string) => void;
  onCopyTranscript: () => void;
  onOpenMeetingFolder: () => Promise<void>;
  isRecording: boolean;
  disableAutoScroll?: boolean;

  // Optional pagination props (when using virtualization)
  usePagination?: boolean;
  segments?: TranscriptSegmentData[];
  hasMore?: boolean;
  isLoadingMore?: boolean;
  totalCount?: number;
  loadedCount?: number;
  onLoadMore?: () => void;

  // Retranscription props
  meetingId?: string;
  meetingFolderPath?: string | null;
  onRefetchTranscripts?: () => Promise<void>;
}

export function TranscriptPanel({
  transcripts,
  customPrompt,
  onPromptChange,
  onCopyTranscript,
  onOpenMeetingFolder,
  isRecording,
  disableAutoScroll = false,
  usePagination = false,
  segments,
  hasMore,
  isLoadingMore,
  totalCount,
  loadedCount,
  onLoadMore,
  meetingId,
  meetingFolderPath,
  onRefetchTranscripts,
}: TranscriptPanelProps) {
  const [jumpRequest, setJumpRequest] = useState<{ timestamp: number; nonce: number } | null>(null);
  const { corrections, progress } = useSlideCorrections(meetingId);
  const [showCorrections,setShowCorrections] = useState(true);
  const [correctionImage,setCorrectionImage] = useState<string|null>(null);
  // Convert transcripts to segments if pagination is not used but we want virtualization
  const convertedSegments = useMemo(() => {
    if (usePagination && segments) {
      return segments;
    }
    // Convert transcripts to segments for virtualization
    return transcripts.map(t => ({
      id: t.id,
      timestamp: t.audio_start_time ?? 0,
      endTime: t.audio_end_time,
      text: t.text,
      confidence: t.confidence,
      speaker: t.speaker,
    }));
  }, [transcripts, usePagination, segments]);
  const displayedSegments=useMemo(()=>showCorrections?convertedSegments.map(s=>({...s,text:correctedSegment(s.text,s.id,corrections)})):convertedSegments,[convertedSegments,showCorrections,corrections]);
  async function copyTranscript(){
    if(!showCorrections||!corrections.length||!meetingId){onCopyTranscript();return;}
    try {
      const data=await invoke<{transcripts:Transcript[]}>('api_get_meeting_transcripts',{meetingId,limit:Math.max(totalCount??0,transcripts.length,1),offset:0});
      const text=data.transcripts.map(t=>`[${screenshotTime(t.audio_start_time??0)}] ${t.speaker?t.speaker+': ':''}${correctedSegment(t.text,t.id,corrections)}`).join('\n');
      await navigator.clipboard.writeText('Image-corrected transcript; original wording is retained in Meetily.\n\n'+text);toast.success('Corrected transcript copied');
    }catch{toast.error('Could not copy the corrected transcript');}
  }

  return (
    <div className="flex h-full min-w-0 w-full bg-white flex-col relative @container">
      {/* Title area */}
      <div className="p-4 border-b border-gray-200">
        <TranscriptButtonGroup
          transcriptCount={usePagination ? (totalCount ?? convertedSegments.length) : (transcripts?.length || 0)}
          onCopyTranscript={()=>void copyTranscript()}
          onOpenMeetingFolder={onOpenMeetingFolder}
          meetingId={meetingId}
          meetingFolderPath={meetingFolderPath}
          onRefetchTranscripts={onRefetchTranscripts}
        />
      </div>

      {meetingId && <ScreenshotGallery meetingId={meetingId} onJump={timestamp => setJumpRequest({ timestamp, nonce: Date.now() })} />}
      {meetingId && meetingFolderPath && <SpeakerControls meetingId={meetingId} onChange={onRefetchTranscripts} />}
      {progress?.stage==='reviewing' && <p role="status" className="border-b bg-blue-50 px-4 py-2 text-sm text-blue-800">Interpreting images: {progress.completed} of {progress.total}</p>}
      {progress?.stage==='curating' && <p role="status" className="border-b bg-blue-50 px-4 py-2 text-sm text-blue-800">Selecting figures across the meeting’s scientific topics…</p>}
      {progress?.stage==='cropping' && <p role="status" className="border-b bg-blue-50 px-4 py-2 text-sm text-blue-800">Cropping relevant scientific content: {progress.completed} of {progress.total}</p>}
      {corrections.length>0 && <div className="max-h-56 overflow-y-auto border-b bg-blue-50 px-4 py-3 text-sm">
        <label className="flex items-center gap-2"><input type="checkbox" checked={showCorrections} onChange={e=>setShowCorrections(e.target.checked)}/>{corrections.length} slide-grounded terminology corrections · original retained</label>
        <details className="mt-2"><summary className="cursor-pointer">Review corrections and source images</summary><ul className="mt-2 space-y-2">{corrections.map((c,i)=><li key={`${c.segment_id}-${i}`}><span>{c.original} → <strong>{c.replacement}</strong> · [{screenshotTime(c.timestamp)}]</span><button className="ml-2 underline" onClick={()=>{if(meetingId)void screenshotService.image(meetingId,c.screenshot_id).then(setCorrectionImage).catch(()=>toast.error('Source image is unavailable'));}}>View source</button></li>)}</ul></details>
      </div>}
      <Dialog open={!!correctionImage} onOpenChange={open=>{if(!open)setCorrectionImage(null);}}><DialogContent className="max-w-5xl"><DialogHeader><DialogTitle>Correction source image</DialogTitle></DialogHeader>{correctionImage && <img src={correctionImage} alt="Original screenshot supporting a terminology correction" className="max-h-[80vh] max-w-full object-contain"/>}</DialogContent></Dialog>

      {/* Transcript content - use virtualized view for better performance */}
      <div className="flex-1 overflow-hidden pb-4">
        <VirtualizedTranscriptView
          segments={displayedSegments}
          isRecording={isRecording}
          isPaused={false}
          isProcessing={false}
          isStopping={false}
          enableStreaming={false}
          showConfidence={true}
          disableAutoScroll={disableAutoScroll}
          hasMore={hasMore}
          isLoadingMore={isLoadingMore}
          totalCount={totalCount}
          loadedCount={loadedCount}
          onLoadMore={onLoadMore}
          jumpRequest={jumpRequest}
        />
      </div>

      {/* Custom prompt input at bottom of transcript section */}
      {!isRecording && convertedSegments.length > 0 && (
        <div className="p-1 border-t border-gray-200">
          <textarea
            placeholder="Add context for AI summary. For example people involved, meeting overview, objective etc..."
            className="w-full px-3 py-2 border border-gray-200 rounded-md text-sm focus:outline-none focus:ring-1 focus:ring-blue-500 focus:border-blue-500 bg-white shadow-sm min-h-[80px] resize-y"
            value={customPrompt}
            onChange={(e) => onPromptChange(e.target.value)}
          />
        </div>
      )}
    </div>
  );
}
