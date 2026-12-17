// Bun shares module mocks across files. Give each native-bridge suite its own process.
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
const cwd = fileURLToPath(new URL('..', import.meta.url));
const suites = [
  'tests/components/transcription-acceleration.test.tsx',
  'tests/components/provider-connections.test.tsx',
  'tests/components/transcript-source-settings.test.tsx',
  'tests/lib/conversation-folders.test.ts',
  'tests/components/appearance.test.tsx',
  'tests/lib/slide-corrections.test.ts',
  'tests/components/screenshot-capture-controls.test.tsx',
  'tests/components/screenshot-gallery.test.tsx',
  'tests/components/recording-controls-stop.test.tsx',
  'tests/components/recording-state-shutdown.test.tsx',
  'tests/components/video-import-dialog.test.tsx',
  'tests/components/speaker-controls.test.tsx',
  'tests/hooks/background-import.test.tsx',
  'tests/lib/illustrated-report.test.ts',
];
for (const file of suites) {
  const args = ['--yes', 'bun@1.4.5', 'test', file];
  const result = process.platform === 'win32'
    ? spawnSync('cmd.exe', ['/d', '/s', '/c', ['npx', ...args].join(' ')], { cwd, stdio: 'inherit' })
    : spawnSync('npx', args, { cwd, stdio: 'inherit' });
  if (result.error) throw result.error;
  if (result.status !== 0) process.exit(result.status || 1);
}
