"""Finish first-run setup with an already configured external summary provider.

Run with Meetily closed, after prepare-local-transcription.py and install-local.ps1.
Does not change model settings, credentials, or permissions, and starts no capture.
"""
import datetime
import json
import os
from pathlib import Path
import shutil
import sqlite3
import runpy
import subprocess

processes = subprocess.run(["tasklist", "/FI", "IMAGENAME eq meetily.exe", "/FO", "CSV", "/NH"], capture_output=True, text=True, check=True)
if '"meetily.exe"' in processes.stdout.lower():
    raise RuntimeError("Close Meetily before finishing its setup.")

root = Path(os.environ["APPDATA"]) / "com.meetily.ai"
with sqlite3.connect((root / "meeting_minutes.sqlite").as_uri() + "?mode=ro", uri=True) as database:
    row = database.execute("SELECT provider,model,customOpenAIConfig FROM settings WHERE id='1'").fetchone()
    if not row or row[0] != "custom-openai" or not row[1]:
        raise RuntimeError("A custom OpenAI summary provider must already be configured.")
    config = json.loads(row[2] or "{}")
    if not config.get("endpoint") or not config.get("model"):
        raise RuntimeError("The existing summary provider is incomplete.")

model_spec = runpy.run_path(str(Path(__file__).with_name("prepare-local-transcription.py")))
model_dir = root / "models" / "parakeet" / model_spec["MODEL"]
for filename, size in model_spec["SIZES"].items():
    path = model_dir / filename
    if not path.is_file() or path.stat().st_size != size:
        raise RuntimeError("The verified Parakeet model must finish installing first.")

path = root / "onboarding-status.json"
data = json.loads(path.read_text(encoding="utf-8")) if path.exists() else {}
now = datetime.datetime.now(datetime.timezone.utc)
if path.exists():
    shutil.copy2(path, path.with_name("onboarding-status.before-external-setup-" + now.strftime("%Y%m%d-%H%M%S") + ".json"))
status = data.setdefault("status", {})
status.update(version="1.0", completed=True, current_step=4, last_updated=now.isoformat())
status["model_status"] = {"parakeet": "downloaded", "summary": "not_downloaded"}
temporary = path.with_suffix(".json.tmp")
temporary.write_text(json.dumps(data, indent=2) + "\n", encoding="utf-8")
temporary.replace(path)
print("First-run workflow completed using the existing external summary provider and installed Parakeet model.")
print("Summary credentials and microphone/system permissions were not changed. No recording was started.")
