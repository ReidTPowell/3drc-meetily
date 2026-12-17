'use client';

import { useEffect, useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { Button } from './ui/button';
import { Input } from './ui/input';
import { Label } from './ui/label';

type ModelOption = { id: string; name: string };
export function ConnectionModelPicker({ id, label = 'Model', value, onChange, endpoint, apiKey, preset, codex = false, enabled = true, disabled = false }: {
  id: string; label?: string; value: string; onChange: (value: string) => void;
  endpoint?: string; apiKey?: string | null; preset?: string; codex?: boolean; enabled?: boolean; disabled?: boolean;
}) {
  const [models, setModels] = useState<ModelOption[]>([]);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState('');
  const [revision, setRevision] = useState(0);
  const [manual, setManual] = useState(false);
  useEffect(() => {
    let current = true;
    setModels([]); setError(''); setManual(false);
    if (!enabled || (!codex && !endpoint?.trim())) { setLoading(false); return; }
    setLoading(true);
    const timer = setTimeout(() => {
      const request = codex
        ? invoke<ModelOption[]>('codex_list_models')
        : invoke<ModelOption[]>('list_connection_models', { endpoint: endpoint!.trim(), apiKey: apiKey?.trim() || null, preset: preset || null });
      request.then(result => { if (current) setModels(result); })
        .catch(error => { if (current) setError(String(error)); })
        .finally(() => { if (current) setLoading(false); });
    }, 500);
    return () => { current = false; clearTimeout(timer); };
  }, [codex, endpoint, apiKey, preset, enabled, revision]);
  const listed = models.some(model => model.id === value);
  return <div className="space-y-2">
    <Label htmlFor={id}>{label}</Label>
    <div className="flex gap-2 items-center">
      <select id={id} value={manual ? '__manual__' : value} disabled={disabled || !enabled}
        className="flex h-10 w-full min-w-0 rounded-md border border-input bg-background px-3 py-2 text-sm text-foreground"
        onChange={event => { const next = event.target.value; setManual(next === '__manual__'); if (next !== '__manual__') onChange(next); }}>
        {!value && <option value="">{loading ? 'Loading models...' : 'Select a model'}</option>}
        {codex && <option value="default">Account default</option>}
        {value && !listed && !(codex && value === 'default') && <option value={value}>{value} (saved model)</option>}
        {models.filter(model => model.id !== 'default').map(model => <option key={model.id} value={model.id}>{model.name === model.id ? model.id : `${model.name} (${model.id})`}</option>)}
        <option value="__manual__">Enter model ID manually...</option>
      </select>
      <Button type="button" variant="outline" disabled={disabled || !enabled || loading} onClick={() => setRevision(value => value + 1)}>{loading ? 'Loading...' : 'Refresh models'}</Button>
    </div>
    {manual && <Input aria-label={`${label} ID`} value={value} disabled={disabled} placeholder="Exact model ID" onChange={event => onChange(event.target.value)} />}
    {error && <p role="alert" className="text-sm text-destructive">{error} You can retry or enter a model ID manually.</p>}
    {!loading && models.length > 0 && value && !listed && !(codex && value === 'default') && <p className="text-sm text-amber-600 dark:text-amber-400">The saved model is not in this connection's model list. Choose an available model above.</p>}
    {models.length > 0 && <p className="text-xs text-muted-foreground">{models.length} models from this connection. Model IDs are used exactly as returned.</p>}
  </div>;
}
