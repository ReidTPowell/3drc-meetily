"""Probe the configured gateway with synthetic material; never print credentials."""
import base64
import json
import pathlib
import sqlite3
import urllib.request
import urllib.error

ROOT = pathlib.Path(__file__).resolve().parents[1]
db = pathlib.Path.home() / 'AppData/Roaming/com.meetily.ai/meeting_minutes.sqlite'
with sqlite3.connect(db) as conn:
    config = json.loads(conn.execute('SELECT customOpenAIConfig FROM settings WHERE id=?', ('1',)).fetchone()[0])

class NoRedirect(urllib.request.HTTPRedirectHandler):
    def redirect_request(self, *args, **kwargs):
        return None

opener = urllib.request.build_opener(NoRedirect())
headers = {'Authorization': 'Bearer ' + (config.get('apiKey') or ''), 'Content-Type': 'application/json'}
try:
    req = urllib.request.Request(config['endpoint'].rstrip('/') + '/models', headers=headers)
    with opener.open(req, timeout=30) as response:
        catalog = json.load(response)
    ids = {m['id'] for m in catalog.get('data', [])}
    print('Gateway reachable; candidate models:', [x for x in ('gpt-4.1', 'gpt-4.1-mini', 'claude-sonnet-4-6', 'gemini-2.5-pro') if x in ids])
    model = 'gpt-4.1' if 'gpt-4.1' in ids else 'gpt-4o'
    png = (ROOT / 'frontend/tests/fixtures/scientific-ocr.png').read_bytes()
    body = {'model': model, 'max_tokens': 500, 'temperature': 0, 'response_format': {'type': 'json_object'}, 'messages': [
        {'role': 'system', 'content': 'Read the supplied synthetic image. Return JSON with visible_text and a brief description. Do not guess unreadable details.'},
        {'role': 'user', 'content': [{'type': 'text', 'text': 'What does this image show?'}, {'type': 'image_url', 'image_url': {'url': 'data:image/png;base64,' + base64.b64encode(png).decode()}}]}
    ]}
    req = urllib.request.Request(config['endpoint'].rstrip('/') + '/chat/completions', headers=headers, data=json.dumps(body).encode())
    with opener.open(req, timeout=90) as response:
        result = json.load(response)
    choice = result['choices'][0]
    print(json.dumps({'model': model, 'finish_reason': choice.get('finish_reason'), 'synthetic_response': choice['message'].get('content'), 'usage': result.get('usage')}, ensure_ascii=True))
except urllib.error.HTTPError as error:
    print('Gateway request failed:', error.code, 'content type:', error.headers.get('Content-Type', 'unknown'))
    raise SystemExit(1)
except Exception as error:
    print('Gateway probe failed:', type(error).__name__)
    raise SystemExit(1)
