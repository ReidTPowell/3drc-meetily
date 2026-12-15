"""Install Meetily's default, pinned Parakeet model without changing providers.

Uses the same upstream revision and exact artifact sizes as Meetily 0.5.0.
Additionally verifies Hugging Face's LFS SHA-256 (or Git blob ID for vocab.txt).
No meeting data or credentials are read or transmitted.
"""
import concurrent.futures
import hashlib
import json
import os
from pathlib import Path
import urllib.request

REPOSITORY = "istupakov/parakeet-tdt-0.6b-v3-onnx"
REVISION = "8f23f0c03c8761650bdb5b40aaf3e40d2c15f1ce"
MODEL = "parakeet-tdt-0.6b-v3-int8"
SIZES = {
    "encoder-model.int8.onnx": 652_183_999,
    "decoder_joint-model.int8.onnx": 18_202_004,
    "nemo128.onnx": 139_764,
    "vocab.txt": 93_939,
}


def install():
    destination = Path(os.environ["APPDATA"]) / "com.meetily.ai" / "models" / "parakeet" / MODEL
    destination.mkdir(parents=True, exist_ok=True)
    url = f"https://huggingface.co/api/models/{REPOSITORY}/revision/{REVISION}?blobs=true"
    with urllib.request.urlopen(url, timeout=30) as response:
        metadata = {entry["rfilename"]: entry for entry in json.load(response)["siblings"]}

    def verified(path, name):
        if not path.exists() or path.stat().st_size != SIZES[name]:
            return False
        entry = metadata[name]
        if entry.get("lfs"):
            expected = entry["lfs"]["sha256"]
            digest = hashlib.sha256()
        else:
            expected = entry["blobId"]
            digest = hashlib.sha1(f"blob {SIZES[name]}\0".encode())
        with path.open("rb") as stream:
            for block in iter(lambda: stream.read(1024 * 1024), b""):
                digest.update(block)
        return digest.hexdigest() == expected

    def download(name):
        final = destination / name
        if verified(final, name):
            print(f"Verified existing {name}", flush=True)
            return
        if final.exists():
            raise RuntimeError(f"Existing {name} differs from the pinned model; leaving it untouched.")
        temporary = destination / (name + ".preparing")
        url = f"https://huggingface.co/{REPOSITORY}/resolve/{REVISION}/{name}?download=true"
        print(f"Downloading {name} ({SIZES[name] / 1_000_000:.1f} MB)", flush=True)
        with urllib.request.urlopen(url, timeout=90) as response, temporary.open("wb") as output:
            total = 0
            announced = 0
            while block := response.read(1024 * 1024):
                output.write(block)
                total += len(block)
                if total - announced >= 50_000_000:
                    print(f"{name}: {total / 1_000_000:.0f} / {SIZES[name] / 1_000_000:.0f} MB", flush=True)
                    announced = total
        if not verified(temporary, name):
            raise RuntimeError(f"Integrity verification failed for {name}; model was not activated.")
        temporary.replace(final)
        print(f"Installed and verified {name}", flush=True)

    with concurrent.futures.ThreadPoolExecutor(max_workers=4) as workers:
        list(workers.map(download, SIZES))
    print(f"Parakeet model ready: {destination}", flush=True)


if __name__ == "__main__":
    install()
