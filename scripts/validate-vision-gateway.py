"""Run opt-in native validation with synthetic data and the configured gateway."""
import argparse
import json
import os
import pathlib
import re
import sqlite3
import subprocess

root = pathlib.Path(__file__).resolve().parents[1]
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument('--test-log', type=pathlib.Path, required=True, help='Log captured from build-local.ps1 -Action Test')
parser.add_argument('--output', type=pathlib.Path, default=root / 'validation-output' / 'vision-synthetic-report.md')
args = parser.parse_args()
raw = args.test_log.read_bytes()
log = raw.decode('utf-16' if raw.startswith((b'\xff\xfe', b'\xfe\xff')) else 'utf-8', errors='replace')
match = re.search(r'Native test executable: (.+)', log)
if not match:
    raise SystemExit('The supplied log does not contain a native test executable. Capture build-local.ps1 -Action Test output first.')
binary = pathlib.Path(match.group(1).strip())
with sqlite3.connect(pathlib.Path.home() / 'AppData/Roaming/com.meetily.ai/meeting_minutes.sqlite') as conn:
    config = json.loads(conn.execute('SELECT customOpenAIConfig FROM settings WHERE id=?', ('1',)).fetchone()[0])
env = os.environ.copy()
env['TAMUS_AI_GATEWAY_API_KEY'] = config.get('apiKey') or ''
env['MEETILY_VISION_ENDPOINT'] = config['endpoint']
destination = args.output
destination.parent.mkdir(parents=True, exist_ok=True)
env['MEETILY_SYNTHETIC_REPORT'] = str(destination)
result = subprocess.run([str(binary), 'screenshots::vision::tests::synthetic_gateway_images_and_report', '--ignored', '--nocapture'], env=env, cwd=root)
raise SystemExit(result.returncode)
