import React from 'react';
import { afterEach, expect, mock, test } from 'bun:test';
import { act, create, type ReactTestRenderer } from 'react-test-renderer';
let status: Record<string, unknown>;
const invoke = mock(async () => status);
mock.module('@tauri-apps/api/core', () => ({ invoke }));
const { TranscriptionAccelerationStatus } = await import('../../src/components/TranscriptionAccelerationStatus');
let renderer: ReactTestRenderer;
afterEach(async () => { await act(async () => renderer?.unmount()); invoke.mockClear(); });
async function render() { await act(async () => { renderer = create(<TranscriptionAccelerationStatus />); }); return JSON.stringify(renderer.toJSON()); }
test('reports active GPU only after the native engine loaded it', async () => {
  status = { modelLoaded: true, usingGpu: true, device: 'Synthetic NVIDIA GPU', description: 'Vulkan GPU acceleration', fallbackReason: null };
  const text = await render(); expect(text).toContain('Transcription: GPU'); expect(text).toContain('Synthetic NVIDIA GPU');
});
test('shows CPU fallback and the native reason', async () => {
  status = { modelLoaded: true, usingGpu: false, device: null, description: 'CPU fallback', fallbackReason: 'No compatible GPU is available.' };
  const text = await render(); expect(text).toContain('Transcription: CPU'); expect(text).toContain('No compatible GPU is available.');
});
test('does not claim a GPU is active before model loading', async () => {
  status = { modelLoaded: false, usingGpu: false, device: null, description: 'Acceleration is checked when the model loads.', fallbackReason: null };
  const text = await render(); expect(text).toContain('GPU preferred, with automatic CPU fallback'); expect(text).toContain('when the model loads');
});
