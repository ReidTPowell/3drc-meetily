'use client';

import { useEffect, useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { emit } from '@tauri-apps/api/event';
import { toast } from 'sonner';
import { Button } from './ui/button';
import { Input } from './ui/input';
import { Label } from './ui/label';
import type { ModelConfig } from '@/services/configService';
import { ConnectionModelPicker } from './ConnectionModelPicker';

type Preset = 'tamu-gateway' | 'tamu-chat' | 'openai-codex';
type Connection = { endpoint: string; apiKey: string | null; model: string; maxTokens: number | null; temperature: number | null; topP: number | null };
const defaults: Record<Exclude<Preset, 'openai-codex'>, Connection> = {
  'tamu-gateway': { endpoint: 'https://gateway.api.tamu.ai/v1', apiKey: null, model: '', maxTokens: 16384, temperature: null, topP: null },
  'tamu-chat': { endpoint: 'https://chat-api.tamu.ai/openai', apiKey: null, model: '', maxTokens: 16384, temperature: null, topP: null },
};
const names: Record<Preset, string> = { 'tamu-gateway': 'TAMU Gateway', 'tamu-chat': 'TAMU AI Chat', 'openai-codex': 'OpenAI Codex' };

export function ProviderConnections({ modelConfig, setModelConfig }: { modelConfig: ModelConfig; setModelConfig: (config: ModelConfig) => void }) {
  const [selected, setSelected] = useState<Preset>('tamu-gateway');
  const [connections, setConnections] = useState(defaults);
  const [codexModel, setCodexModel] = useState('default');
  const [status, setStatus] = useState<{ installed: boolean; signedIn: boolean; message: string } | null>(null);
  const [busy, setBusy] = useState(false);
  const [signingIn, setSigningIn] = useState(false);
  const [loaded, setLoaded] = useState(false);
  const [error, setError] = useState('');
  const refreshCodex = async () => setStatus(await invoke('codex_connection_status'));
  useEffect(() => {
    if (selected !== 'openai-codex') return;
    const refresh = () => { refreshCodex().catch(() => {}); };
    refresh();
    if (typeof window !== 'undefined') {
      window.addEventListener('focus', refresh);
      return () => window.removeEventListener('focus', refresh);
    }
  }, [selected]);
  useEffect(() => {
    invoke<{ id: string; config: Connection }[]>('provider_connections').then(saved => {
      setConnections(previous => {
        const next = { ...previous };
        for (const entry of saved) if (entry.id === 'tamu-gateway' || entry.id === 'tamu-chat') next[entry.id] = entry.config;
        return next;
      });
      setLoaded(true);
    }).catch(() => setError('Could not load saved connections. Reopen Settings to try again.'));
    refreshCodex().catch(() => {});
  }, []);
  useEffect(() => {
    if (modelConfig.provider === 'openai-codex') {
      setSelected('openai-codex'); setCodexModel(modelConfig.model || 'default');
    } else if (modelConfig.customOpenAIEndpoint?.includes('chat-api.tamu.ai')) setSelected('tamu-chat');
  }, [modelConfig.provider, modelConfig.customOpenAIEndpoint, modelConfig.model]);
  const connection = selected === 'openai-codex' ? null : connections[selected];
  const update = (value: Partial<Connection>) => {
    if (selected !== 'openai-codex') setConnections(previous => ({ ...previous, [selected]: { ...previous[selected], ...value } }));
  };
  const open = (url: string) => invoke('open_external_url', { url }).catch(() => toast.error('Could not open your browser.'));
  const activateConnection = async () => {
    setBusy(true); setError('');
    try {
      let next: ModelConfig;
      if (selected === 'openai-codex') {
        const current = await invoke<{ signedIn: boolean }>('codex_connection_status');
        if (!current.signedIn) throw new Error('Select Sign in with ChatGPT and finish signing in first.');
        next = { ...modelConfig, provider: 'openai-codex', model: codexModel.trim() || 'default', apiKey: null, customOpenAIEndpoint: null, customOpenAIModel: null, customOpenAIApiKey: null };
      } else {
        const config = { ...connections[selected], endpoint: connections[selected].endpoint.trim(), model: connections[selected].model.trim(), apiKey: connections[selected].apiKey?.trim() || null };
        if (!config.model || !config.apiKey) throw new Error('Enter your API key and exact model ID first.');
        await invoke('save_provider_connection', { id: selected, config });
        await invoke('api_save_custom_openai_config', config);
        next = { ...modelConfig, provider: 'custom-openai', model: config.model, apiKey: null, customOpenAIEndpoint: config.endpoint, customOpenAIModel: config.model, customOpenAIApiKey: config.apiKey, maxTokens: config.maxTokens, temperature: config.temperature, topP: config.topP };
      }
      await invoke('api_save_model_config', { provider: next.provider, model: next.model, whisperModel: next.whisperModel, apiKey: null, ollamaEndpoint: next.ollamaEndpoint || null });
      setModelConfig(next);
      await emit('model-config-updated', next);
      toast.success(`Using ${names[selected]}`);
    } catch (error) { setError(error instanceof Error ? error.message : String(error)); }
    finally { setBusy(false); }
  };
  const signIn = async () => {
    setBusy(true); setSigningIn(true); setError('');
    try { await invoke('codex_sign_in'); await refreshCodex(); await activateConnection(); }
    catch (error) { setError(String(error)); }
    finally { setBusy(false); setSigningIn(false); }
  };
  const test = async () => {
    setBusy(true); setError('');
    try {
      if (connection) await invoke('api_test_custom_openai_connection', { endpoint: connection.endpoint.trim(), apiKey: connection.apiKey?.trim() || null, model: connection.model.trim() });
      else await invoke('codex_test_connection', { model: codexModel.trim() || 'default' });
      toast.success('Connection verified');
    } catch (error) { setError(String(error)); }
    finally { setBusy(false); }
  };
  const active = modelConfig.provider === 'openai-codex' ? 'OpenAI Codex' : modelConfig.provider === 'custom-openai' ? (modelConfig.customOpenAIEndpoint?.includes('chat-api.tamu.ai') ? 'TAMU AI Chat' : modelConfig.customOpenAIEndpoint?.includes('gateway.api.tamu.ai') ? 'TAMU Gateway' : 'Custom Server') : modelConfig.provider;
  return <section className="rounded-lg border p-4 space-y-3" aria-label="Quick provider connections">
    <div><h4 className="font-semibold">Provider connections</h4><p className="text-sm text-muted-foreground">Active: {active}. Each TAMU connection keeps its own key and model.</p></div>
    <div className="flex flex-wrap gap-2" role="group" aria-label="Choose a connection">
      {(Object.keys(names) as Preset[]).map(id => <Button key={id} type="button" variant={selected === id ? 'default' : 'outline'} aria-pressed={selected === id} disabled={busy} onClick={() => { setSelected(id); setError(''); }}>{names[id]}</Button>)}
    </div>
    {connection ? <>
      <Label htmlFor="preset-endpoint">API base URL</Label><Input id="preset-endpoint" value={connection.endpoint} disabled={busy || !loaded} onChange={e => update({ endpoint: e.target.value })} />
      <Label htmlFor="preset-key">API key</Label><Input id="preset-key" type="password" autoComplete="off" value={connection.apiKey || ''} disabled={busy || !loaded} onChange={e => update({ apiKey: e.target.value })} />
      <ConnectionModelPicker id="preset-model" label="Model" value={connection.model} onChange={model => update({ model })} endpoint={connection.endpoint} apiKey={connection.apiKey} preset={selected} enabled={loaded && !!connection.apiKey?.trim()} disabled={busy} />
      {!connection.apiKey?.trim() && <p className="text-xs text-muted-foreground">Enter your API key to load the available models.</p>}
      <div className="flex flex-wrap gap-2">
        <Button type="button" variant="outline" disabled={busy} onClick={() => open(selected === 'tamu-chat' ? 'https://chat.tamu.ai' : 'https://docs.tamus.ai')}>{selected === 'tamu-chat' ? 'Open TAMU sign-in' : 'Gateway setup'}</Button>
        <Button type="button" variant="outline" disabled={busy} onClick={() => open(selected === 'tamu-chat' ? 'https://docs.tamus.ai/docs/prod/api-tool/api-docs' : 'https://docs.tamus.ai')}>API key instructions</Button>
        <Button type="button" variant="outline" disabled={busy || !connection.model || !connection.apiKey} onClick={test}>Test connection</Button>
      </div>
      <p className="text-xs text-muted-foreground">{selected === 'tamu-chat' ? 'Sign in to TAMU in your browser, create an API key, and paste it here once. Browser sign-in alone does not authenticate API calls.' : 'Follow your institution?s Gateway setup, including its Cloudflare/WARP connection if required. Enter the key or account identifier specified by that setup.'} Saved credentials are protected by your Windows account.</p>
    </> : <>
      <p className="text-sm">{status?.message || 'Checking Codex…'}</p>
      <div className="flex flex-wrap gap-2"><Button type="button" disabled={busy || !status?.installed} onClick={signIn}>{signingIn ? 'Complete sign-in in your browser…' : 'Sign in with ChatGPT'}</Button><Button type="button" variant="outline" disabled={busy} onClick={() => refreshCodex().catch(error => setError(String(error)))}>Refresh status</Button><Button type="button" variant="outline" disabled={busy || !status?.signedIn} onClick={test}>Test Codex connection</Button>{status?.signedIn && <Button type="button" variant="outline" disabled={busy} onClick={async () => { setBusy(true); try { await invoke('codex_sign_out'); await refreshCodex(); } catch (error) { setError(String(error)); } finally { setBusy(false); } }}>Sign out</Button>}</div>
      <ConnectionModelPicker id="codex-model" label="Codex model" value={codexModel} onChange={setCodexModel} codex enabled={!!status?.signedIn} disabled={busy} />
      <p className="text-xs text-muted-foreground">Signing in activates Codex for summaries. Choose Account default or a model available to your account. Test Codex connection verifies a complete backend response. Usage follows your account’s limits; coding tools are disabled.</p>
    </>}
    <p className="text-xs text-muted-foreground">Scientific image analysis uses the connection separately approved in Image Analysis settings. Review that destination when changing providers.</p>
    {error && <p role="alert" className="text-sm text-destructive break-words">{error}</p>}
    <Button type="button" onClick={activateConnection} disabled={busy || !loaded}>Use {names[selected]}</Button>
  </section>;
}
