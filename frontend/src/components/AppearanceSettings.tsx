'use client';

import { Laptop, Moon, Sun } from 'lucide-react';
import { useTheme, type Appearance } from '@/contexts/ThemeContext';

export function AppearanceSettings() {
  const { appearance, setAppearance } = useTheme();
  return <section className="rounded-lg border bg-card p-6 shadow-sm" aria-labelledby="appearance-heading">
    <h3 id="appearance-heading" className="mb-2 text-lg font-semibold">Appearance</h3>
    <p className="mb-4 text-sm text-muted-foreground">Choose a theme. System follows your Windows appearance automatically.</p>
    <div className="flex gap-2" role="group" aria-label="Appearance">
      {([['light', Sun], ['dark', Moon], ['system', Laptop]] as const).map(([mode, Icon]) =>
        <button key={mode} type="button" aria-pressed={appearance === mode}
          onClick={() => setAppearance(mode as Appearance)}
          className={`flex flex-1 items-center justify-center gap-2 rounded-md border px-4 py-3 text-sm capitalize transition-colors ${appearance === mode ? 'border-blue-500 bg-accent font-semibold' : 'hover:bg-muted'}`}>
          <Icon size={17} />{mode}
        </button>)}
    </div>
  </section>;
}
