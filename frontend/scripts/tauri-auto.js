#!/usr/bin/env node
/**
 * Auto-detect GPU and run Tauri with appropriate features
 */

const { execSync, spawnSync } = require('child_process');
const path = require('path');
const fs = require('fs');
const os = require('os');

// Get the command (dev or build)
const command = process.argv[2];
if (!command || !['dev', 'build'].includes(command)) {
  console.error('Usage: node tauri-auto.js [dev|build]');
  process.exit(1);
}

// Detect GPU feature
let feature = '';

// Check for environment variable override first
if (process.env.TAURI_GPU_FEATURE) {
  feature = process.env.TAURI_GPU_FEATURE;
  console.log(`🔧 Using forced GPU feature from environment: ${feature}`);
} else if (os.platform() === 'win32') {
  // Prefer any compatible Windows GPU, with CPU fallback at runtime.
  feature = 'vulkan';
} else {
  try {
    const result = execSync('node scripts/auto-detect-gpu.js', {
      encoding: 'utf8',
      stdio: ['pipe', 'pipe', 'inherit']
    });
    feature = result.trim();
  } catch (err) {
    // If detection fails, continue with no features
  }
}

console.log(''); // Empty line for spacing

// Platform-specific environment variables
const platform = os.platform();
const env = { ...process.env };

if (platform === 'linux' && feature === 'cuda') {
  console.log('🐧 Linux/CUDA detected: Setting CMAKE flags for NVIDIA GPU');
  env.CMAKE_CUDA_ARCHITECTURES = '75';
  env.CMAKE_CUDA_STANDARD = '17';
  env.CMAKE_POSITION_INDEPENDENT_CODE = 'ON';
}

// Invoke the CLI without shell interpolation.
const knownFeatures = new Set(['none', 'cuda', 'vulkan', 'metal', 'coreml', 'hipblas', 'openblas', 'openmp', '']);
if (!knownFeatures.has(feature)) { console.error('Unsupported GPU feature.'); process.exit(1); }
const args = [command, ...process.argv.slice(3)];
if (feature && feature !== 'none') args.push('--features', feature);
console.log(`Building with ${feature && feature !== 'none' ? feature : 'CPU'} support`);
const cli = path.join(path.dirname(require.resolve('@tauri-apps/cli/package.json')), 'tauri.js');
const result = spawnSync(process.execPath, [cli, ...args], { stdio: 'inherit', env });
if (result.error) { console.error(result.error.message); process.exit(1); }
process.exit(result.status ?? 1);
