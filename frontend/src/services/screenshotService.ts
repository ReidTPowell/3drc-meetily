import { invoke } from '@tauri-apps/api/core';

export interface CaptureRegion { x: number; y: number; width: number; height: number }
export type CaptureTarget = { kind: 'window'; window_id: number; process_id: number } | { kind: 'monitor'; monitor_id: number };
export interface CaptureSelection { target: CaptureTarget; region: CaptureRegion | null }
export interface CaptureSource { target: CaptureTarget; title: string; app: string }
export interface CaptureStatus { selection: CaptureSelection | null; running: boolean; count: number; warning: string | null }
export interface Screenshot { id: string; filename: string; timestamp: number; width: number; height: number }

export function captureSourceKey(source: CaptureSource): string {
  return source.target.kind === 'window' ? `window:${source.target.window_id}` : `monitor:${source.target.monitor_id}`;
}

export const screenshotService = {
  status: () => invoke<CaptureStatus>('screenshot_status'),
  sources: () => invoke<CaptureSource[]>('screenshot_sources'),
  preview: (selection: CaptureSelection) => invoke<string>('screenshot_preview', { selection }),
  select: (selection: CaptureSelection | null) => invoke<void>('screenshot_select', { selection }),
  list: (meetingId: string) => invoke<Screenshot[]>('screenshot_list', { meetingId }),
  image: (meetingId: string, screenshotId: string, thumbnail = false) => invoke<string>('screenshot_image', { meetingId, screenshotId, thumbnail }),
  cropImage: (meetingId: string, screenshotId: string, region: CaptureRegion) => invoke<string>('screenshot_crop_image', { meetingId, screenshotId, region }),
  delete: (meetingId: string, screenshotId: string) => invoke<void>('screenshot_delete', { meetingId, screenshotId }),
};

export function screenshotTime(seconds: number): string {
  const time = Math.max(0, Math.floor(seconds));
  return `${Math.floor(time / 60).toString().padStart(2, '0')}:${(time % 60).toString().padStart(2, '0')}`;
}
