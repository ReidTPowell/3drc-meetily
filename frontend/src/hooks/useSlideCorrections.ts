'use client';
import { useEffect, useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import type { SlideCorrection } from '@/lib/slide-corrections';

interface Progress { meeting_id:string; completed:number; total:number; stage:string }
export function useSlideCorrections(meetingId?:string) {
  const [corrections,setCorrections]=useState<SlideCorrection[]>([]);
  const [progress,setProgress]=useState<Progress|null>(null);
  useEffect(()=>{
    let live=true;let dispose:(()=>void)|undefined;
    setCorrections([]);setProgress(null);
    if(!meetingId)return;
    const refresh=()=>invoke<SlideCorrection[]>('scientific_transcript_corrections',{meetingId}).then(c=>{if(live)setCorrections(c);}).catch(()=>{});
    void refresh();
    void listen<Progress>('scientific-vision-progress',event=>{
      if(!live||event.payload.meeting_id!==meetingId)return;
      setProgress(event.payload);
      if(event.payload.stage==='complete')void refresh();
    }).then(fn=>{if(live)dispose=fn;else fn();});
    return()=>{live=false;dispose?.();};
  },[meetingId]);
  return {corrections,progress};
}
