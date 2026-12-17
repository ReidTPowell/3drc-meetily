import React from 'react';
import { afterEach, expect, mock, test } from 'bun:test';
import { act, create, type ReactTestRenderer } from 'react-test-renderer';

const gateway = { endpoint: 'https://gateway.api.tamu.ai/v1', apiKey: 'synthetic-gateway-key', model: 'gateway-model', maxTokens: 16384, temperature: null, topP: null };
let signedIn = false;
const invoke = mock(async (command: string, _args?: unknown): Promise<any> => {
  if (command === 'provider_connections') return [{ id: 'tamu-gateway', config: gateway }];
  if (command === 'codex_connection_status') return { installed: true, signedIn, message: signedIn ? 'Signed in' : 'Sign in' };
  if (command === 'codex_sign_in') signedIn = true;
  if (command === 'codex_list_models') return [{ id: 'account-model', name: 'Account model' }];
  if (command === 'list_connection_models') return [{ id: (_args as any).preset === 'tamu-chat' ? 'protected.gpt-4.1' : 'gpt-4.1', name: 'GPT 4.1' }];
});
const emit = mock(async () => {});
mock.module('@tauri-apps/api/core', () => ({ invoke }));
mock.module('@tauri-apps/api/event', () => ({ emit }));
mock.module('sonner', () => ({ toast: { success: mock(), error: mock() } }));
const { ProviderConnections } = await import('../../src/components/ProviderConnections');
let renderer: ReactTestRenderer;
const setModelConfig = mock();
afterEach(async () => { await act(async () => renderer?.unmount()); invoke.mockClear(); emit.mockClear(); setModelConfig.mockClear(); signedIn = false; });
async function render() { await act(async () => { renderer = create(<ProviderConnections modelConfig={{ provider: 'custom-openai', model: 'gateway-model', whisperModel: 'base', customOpenAIEndpoint: gateway.endpoint }} setModelConfig={setModelConfig} />); }); }
async function click(text: string) { await act(async () => { await renderer.root.findAllByType('button').find(button => React.Children.toArray(button.props.children).join('') === text)!.props.onClick(); }); }

test('TAMU presets retain separate credentials and activate the chosen model', async () => {
  await render();
  await click('TAMU AI Chat');
  expect(renderer.root.findByProps({ id: 'preset-key' }).props.value).toBe('');
  await act(async () => { renderer.root.findByProps({ id: 'preset-key' }).props.onChange({ target: { value: 'synthetic-chat-key' } }); renderer.root.findByType('select').props.onChange({ target: { value: 'chat-model' } }); });
  await click('TAMU Gateway');
  expect(renderer.root.findByProps({ id: 'preset-key' }).props.value).toBe('synthetic-gateway-key');
  await click('TAMU AI Chat');
  await click('Use TAMU AI Chat');
  expect(invoke).toHaveBeenCalledWith('save_provider_connection', { id: 'tamu-chat', config: { ...gateway, endpoint: 'https://chat-api.tamu.ai/openai', apiKey: 'synthetic-chat-key', model: 'chat-model' } });
  expect(setModelConfig.mock.calls[0][0].model).toBe('chat-model');
});

test('Codex requires sign-in and never receives the TAMU key', async () => {
  await render(); await click('OpenAI Codex'); await click('Use OpenAI Codex');
  expect(setModelConfig).not.toHaveBeenCalled();
  await click('Sign in with ChatGPT'); await click('Use OpenAI Codex');
  expect(invoke).toHaveBeenCalledWith('codex_sign_in');
  const saved = invoke.mock.calls.find(call => call[0] === 'api_save_model_config')![1] as any;
  expect(saved.provider).toBe('openai-codex'); expect(saved.apiKey).toBeNull(); expect(saved.model).toBe('default');
});

test('successful browser sign-in activates Codex and supports a backend test', async () => {
  await render(); await click('OpenAI Codex'); await click('Sign in with ChatGPT');
  expect(setModelConfig.mock.calls[0][0].provider).toBe('openai-codex');
  await click('Test Codex connection');
  expect(invoke).toHaveBeenCalledWith('codex_test_connection', { model: 'default' });
});

test('dropdowns load the selected connection catalog and preserve exact model IDs', async () => {
  await render();
  await act(async () => { await new Promise(resolve => setTimeout(resolve, 650)); });
  expect(invoke).toHaveBeenCalledWith('list_connection_models', { endpoint: gateway.endpoint, apiKey: gateway.apiKey, preset: 'tamu-gateway' });
  expect(renderer.root.findAllByType('option').some(option => option.props.value === 'gpt-4.1')).toBe(true);
  await click('TAMU AI Chat');
  await act(async () => { renderer.root.findByProps({ id: 'preset-key' }).props.onChange({ target: { value: 'synthetic-chat-key' } }); });
  await act(async () => { await new Promise(resolve => setTimeout(resolve, 650)); });
  expect(invoke).toHaveBeenCalledWith('list_connection_models', { endpoint: 'https://chat-api.tamu.ai/openai', apiKey: 'synthetic-chat-key', preset: 'tamu-chat' });
  expect(renderer.root.findAllByType('option').some(option => option.props.value === 'gpt-4.1')).toBe(false);
  await act(async () => { renderer.root.findByType('select').props.onChange({ target: { value: 'protected.gpt-4.1' } }); });
  await click('Use TAMU AI Chat');
  expect(setModelConfig.mock.calls[0][0].model).toBe('protected.gpt-4.1');
  await click('OpenAI Codex');
  await click('Sign in with ChatGPT');
  await act(async () => { await new Promise(resolve => setTimeout(resolve, 650)); });
  expect(invoke).toHaveBeenCalledWith('codex_list_models');
  expect(renderer.root.findAllByType('option').some(option => option.props.value === 'account-model')).toBe(true);
});
