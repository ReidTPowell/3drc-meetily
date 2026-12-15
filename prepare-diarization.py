"""Stage pinned local speaker-separation assets; never uploads meeting data."""
from pathlib import Path, PurePosixPath
import hashlib
import json
import shutil
import tarfile
import urllib.request

ROOT = Path(__file__).resolve().parent
CACHE = ROOT.parent / "diarization-downloads"
OUTPUT = ROOT / "local-runtime" / "diarization"
ASSETS = [
    ("runtime.tar.bz2", "v2.0.4/sherpa-onnx-v2.0.4-win-x64-shared-MD-Release-no-tts.tar.bz2", 27600878,
     "1499cb2ef70798fec2cd9061ef7d632b4cd437bb6505d253d19f8fa4156bba24"),
    ("segmentation.tar.bz2", "speaker-segmentation-models/sherpa-onnx-pyannote-segmentation-3-0.tar.bz2", 6958444,
     "24615ee884c897d9d2ba09bb4d30da6bb1b15e685065962db5b02e76e4996488"),
    ("embedding.onnx", "speaker-recongition-models/nemo_en_titanet_small.onnx", 40257283,
     "ad4a1802485d8b34c722d2a9d04249662f2ece5d28a7a039063ca22f515a789e"),
]

def main():
    CACHE.mkdir(parents=True, exist_ok=True)
    OUTPUT.mkdir(parents=True, exist_ok=True)
    manifest = []
    for name, release, size, expected in ASSETS:
        url = "https://github.com/k2-fsa/sherpa-onnx/releases/download/" + release
        cached = CACHE / name
        if not cached.exists():
            temporary = cached.with_suffix(cached.suffix + ".download")
            urllib.request.urlretrieve(url, temporary)
            temporary.replace(cached)
        digest = hashlib.file_digest(cached.open("rb"), "sha256").hexdigest()
        if cached.stat().st_size != size or digest != expected:
            raise RuntimeError(f"Asset integrity check failed: {name}")
        manifest.append({"name": name, "url": url, "sha256": digest, "bytes": size})
        if name.endswith(".bz2"):
            with tarfile.open(cached) as archive:
                for member in archive.getmembers():
                    leaf = PurePosixPath(member.name).name
                    keep = (name.startswith("runtime") and (leaf == "sherpa-onnx-offline-speaker-diarization.exe" or leaf.endswith(".dll"))) or (
                        name.startswith("segmentation") and leaf in ("model.onnx", "LICENSE", "README.md"))
                    if keep and member.isfile():
                        target = OUTPUT / ("segmentation-" + leaf if name.startswith("segmentation") else leaf)
                        with archive.extractfile(member) as source, target.open("wb") as output:
                            shutil.copyfileobj(source, output)
        else:
            shutil.copy2(cached, OUTPUT / name)
    (OUTPUT / "assets.json").write_text(json.dumps(manifest, indent=2), encoding="utf8")
    for name, url in [
        ("SHERPA-LICENSE", "https://raw.githubusercontent.com/k2-fsa/sherpa-onnx/v2.0.4/LICENSE"),
        ("NEMO-LICENSE", "https://raw.githubusercontent.com/NVIDIA/NeMo/main/LICENSE"),
    ]:
        if not (OUTPUT / name).exists():
            urllib.request.urlretrieve(url, OUTPUT / name)
    print(f"Verified and staged {len(ASSETS)} local diarization assets at {OUTPUT}")

if __name__ == "__main__":
    main()
