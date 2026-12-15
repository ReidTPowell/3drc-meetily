"""Reframe saved scientific figures; retain source images, prose, and a DB backup.

Calculate first (native production crop implementation), inspect previews, then --apply.
No transcript or API key is printed. Requires the explicitly enabled vision gateway.
"""
import argparse
import hashlib
import json
import os
import pathlib
import re
import sqlite3
import subprocess
from datetime import datetime

root = pathlib.Path(__file__).resolve().parents[1]
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument('--meeting-id', required=True)
parser.add_argument('--test-log', type=pathlib.Path, default=root.parent / 'crop-tests.log')
parser.add_argument('--apply', action='store_true')
parser.add_argument('--synthetic', action='store_true')
args = parser.parse_args()
profile = pathlib.Path(os.environ['APPDATA']) / 'com.meetily.ai'
db = profile / 'meeting_minutes.sqlite'
work = pathlib.Path(os.environ['LOCALAPPDATA']) / 'MeetilyScreenshots' / 'crop-repair' / args.meeting_id
work.mkdir(parents=True, exist_ok=True)
request_path = work / 'request.json'
output = work / 'boxes.json'
pattern = re.compile(r'meetily-crop://local/' + re.escape(args.meeting_id) + r'/([a-f0-9-]{36})(?:\?[^\s)"<>]+)?')

with sqlite3.connect(db) as conn:
    result = conn.execute('SELECT result FROM summary_processes WHERE meeting_id=?', (args.meeting_id,)).fetchone()[0]
    current_hash = hashlib.sha256(result.encode()).hexdigest()
    if args.apply:
        request = json.loads(request_path.read_text())
        if current_hash != request['result_hash']:
            raise SystemExit('Summary changed since framing; calculate again before applying.')
        boxes = json.loads(output.read_text())
        if set(boxes) != set(request['ids']):
            raise SystemExit('Crop calculation is incomplete; saved report was not modified.')
        for box in boxes.values():
            x,y,w,h = (box[k] for k in ('x','y','width','height'))
            if not (0 <= x and 0 <= y and w >= .05 and h >= .05 and x+w <= 1.000001 and y+h <= 1.000001):
                raise SystemExit('Invalid crop; report was not modified.')
        backup = work / ('before-crops-' + datetime.now().strftime('%Y%m%d-%H%M%S') + '.sqlite')
        with sqlite3.connect(backup) as destination:
            conn.backup(destination)
        def replace(match):
            b = boxes[match[1]]
            base = match[0].split('?')[0]
            return base + '?' + '&'.join(f'{key}={b[field]:.8f}' for key,field in [('x','x'),('y','y'),('w','width'),('h','height')])
        def walk(value):
            if isinstance(value,str): return pattern.sub(replace,value)
            if isinstance(value,list): return [walk(v) for v in value]
            if isinstance(value,dict): return {k:walk(v) for k,v in value.items()}
            return value
        original = json.loads(result)
        updated = walk(original)
        def strip(value):
            if isinstance(value,str): return pattern.sub(lambda m:m[0].split('?')[0],value)
            if isinstance(value,list): return [strip(v) for v in value]
            if isinstance(value,dict): return {k:strip(v) for k,v in value.items()}
            return value
        assert strip(original) == strip(updated), 'Unexpected prose change'
        conn.execute('UPDATE summary_processes SET result=? WHERE meeting_id=? AND result=?', (json.dumps(updated,ensure_ascii=False),args.meeting_id,result))
        conn.commit()
        print(f'Updated {len(boxes)} saved figure crops; report prose and originals preserved. Backup: {backup}')
        raise SystemExit(0)
    config = json.loads(conn.execute('SELECT customOpenAIConfig FROM settings WHERE id=?',('1',)).fetchone()[0])
    settings = json.loads((profile / 'scientific-vision.json').read_text())
    if not settings['enabled'] or settings['approved_endpoint'].rstrip('/') != config['endpoint'].rstrip('/') or settings['model'] != 'gpt-4.1':
        raise SystemExit('Enable and verify the GPT-4.1 scientific vision gateway first.')
    folder = conn.execute('SELECT folder_path FROM meetings WHERE id=?',(args.meeting_id,)).fetchone()[0]
    ids = list(dict.fromkeys(pattern.findall(json.loads(result)['markdown'])))
    if not ids: raise SystemExit('No local figures found in this report.')
    request = dict(folder=folder,ids=ids,output=str(output),previews=str(work/'previews'),result_hash=current_hash)
    request_path.write_text(json.dumps(request),encoding='utf-8')

raw = args.test_log.read_bytes()
log = raw.decode('utf-16' if raw.startswith((b'\xff\xfe', b'\xfe\xff')) else 'utf-8',errors='replace')
binary = re.search(r'Native test executable: (.+)',log).group(1).strip()
env = os.environ.copy()
env.update(TAMUS_AI_GATEWAY_API_KEY=config.get('apiKey') or '',MEETILY_VISION_ENDPOINT=config['endpoint'],MEETILY_CROP_REPAIR_REQUEST=str(request_path))
prefix = 'screenshots::vision::figure_crop::tests::'
if args.synthetic:
    subprocess.run([binary,prefix+'synthetic_gateway_tight_crop','--ignored','--nocapture'],env=env,cwd=root,check=True)
subprocess.run([binary,prefix+'repair_saved_figure_boxes','--ignored','--nocapture'],env=env,cwd=root,check=True)
print(f'Calculated {len(ids)} crops. Inspect previews in {work / "previews"}, then run with --apply.')
