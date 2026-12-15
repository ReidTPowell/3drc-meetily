'use client';
import { Toaster } from 'sonner';
import { useTheme } from '@/contexts/ThemeContext';
export function ThemedToaster() {
  const { resolvedTheme } = useTheme();
  return <Toaster theme={resolvedTheme} position="bottom-center" richColors closeButton />;
}
