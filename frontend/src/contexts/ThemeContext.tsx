'use client';

import { createContext, useContext, useEffect, useState, type ReactNode } from 'react';

export type Appearance = 'light' | 'dark' | 'system';
export const APPEARANCE_KEY = 'meetily.appearance';
export function validAppearance(value: unknown): Appearance {
  return value === 'light' || value === 'dark' ? value : 'system';
}
export function resolveAppearance(mode: Appearance, systemDark: boolean): 'light' | 'dark' {
  return mode === 'system' ? (systemDark ? 'dark' : 'light') : mode;
}

const ThemeContext = createContext({
  appearance: 'system' as Appearance,
  resolvedTheme: 'light' as 'light' | 'dark',
  setAppearance: (_value: Appearance) => {},
});

export function ThemeProvider({ children }: { children: ReactNode }) {
  const [appearance, updateAppearance] = useState<Appearance>('system');
  const [resolvedTheme, setResolvedTheme] = useState<'light' | 'dark'>('light');
  useEffect(() => {
    const media = window.matchMedia('(prefers-color-scheme: dark)');
    let mode: Appearance = 'system';
    try { mode = validAppearance(localStorage.getItem(APPEARANCE_KEY)); } catch { /* session-only preference */ }
    updateAppearance(mode);
    const apply = () => {
      const resolved = resolveAppearance(mode, media.matches);
      document.documentElement.classList.toggle('dark', resolved === 'dark');
      document.documentElement.style.colorScheme = resolved;
      setResolvedTheme(resolved);
      if ('__TAURI_INTERNALS__' in window) {
        void import('@tauri-apps/api/window').then(({getCurrentWindow})=>getCurrentWindow().setTheme(mode==='system'?null:mode)).catch(()=>{});
      }
    };
    const change = (event: Event) => {
      const value = event instanceof CustomEvent ? event.detail : (event as StorageEvent).newValue;
      if (event instanceof StorageEvent && event.key !== APPEARANCE_KEY) return;
      mode = validAppearance(value);
      updateAppearance(mode);
      apply();
    };
    apply();
    media.addEventListener('change', apply);
    window.addEventListener('meetily-appearance', change);
    window.addEventListener('storage', change);
    return () => {
      media.removeEventListener('change', apply);
      window.removeEventListener('meetily-appearance', change);
      window.removeEventListener('storage', change);
    };
  }, []);

  function setAppearance(value: Appearance) {
    const mode = validAppearance(value);
    try { localStorage.setItem(APPEARANCE_KEY, mode); } catch { /* still apply for this session */ }
    window.dispatchEvent(new CustomEvent('meetily-appearance', { detail: mode }));
  }
  return <ThemeContext.Provider value={{ appearance, resolvedTheme, setAppearance }}>{children}</ThemeContext.Provider>;
}

export const useTheme = () => useContext(ThemeContext);
