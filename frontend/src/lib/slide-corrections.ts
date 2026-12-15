export interface SlideCorrection {
  segment_id: string; original: string; replacement: string; visible_label: string;
  confidence: number; screenshot_id: string; timestamp: number;
}
/** Retain raw segments; changes are an explicitly labeled display/report overlay. */
export function correctedSegment(text: string, segmentId: string, corrections: SlideCorrection[]): string {
  let corrected = text;
  const replacements=corrections.filter(c=>c.segment_id===segmentId && c.original && text.split(c.original).length===2)
    .map(c=>({...c,offset:text.indexOf(c.original)})).sort((a,b)=>b.offset-a.offset);
  let lastStart=text.length;
  for(const c of replacements){
    if(c.offset+c.original.length>lastStart)continue;
    corrected=corrected.slice(0,c.offset)+c.replacement+corrected.slice(c.offset+c.original.length);
    lastStart=c.offset;
  }
  return corrected;
}
