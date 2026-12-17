"""Build an allowlisted, per-user NSIS installer from verified release outputs.

Run after build-local.ps1 -Action Build. Python 3.11+ and Windows are required.
No database, user profile, settings, recordings, logs or debug symbols are read.
"""
from pathlib import Path, PurePosixPath
import argparse
import hashlib
import json
import os
import shutil
import subprocess
import tarfile
import tempfile
import urllib.request
import zipfile

ROOT = Path(__file__).resolve().parents[1]
PINS = {
    "nsis-3.11.zip": ("https://github.com/tauri-apps/binary-releases/releases/download/nsis-3.11/nsis-3.11.zip", "c7d27f780ddb6cffb4730138cd1591e841f4b7edb155856901cdf5f214394fa1"),
    "codex-x86_64-pc-windows-msvc.exe.zip": ("https://github.com/openai/codex/releases/download/rust-v0.177.4/codex-x86_64-pc-windows-msvc.exe.zip", "f981b85130babc82ad8618d4c132639e082574ce2efbe4ce4b941f44e4628f3b"),
    "ffmpeg-8.0.1-essentials_build.zip": ("https://github.com/Zackriya-Solutions/ffmpeg-binaries/releases/download/0.0.1/ffmpeg-8.0.1-essentials_build.zip", "e2aaeaa0fdbc397d4794828086424d4aaa2102cef1fb6874f6ffd29c0b88b673"),
}
CODEX_SHA = "a7e945068d6eee4c2f6ffbaf0e7532fb1f2fbee787f87c967c0303d81a19b03b"
FFMPEG_SHA = "cd3baed3247cdb75db64f6f6d7921669d1afd9750b59c6c88a6ff9e68bf94b7c"
ORT = {
    "onnxruntime.dll": "579b636403983254346a5c1d80bd28f1519cd1e284cd204f8d4ff41f8d711559",
    "onnxruntime_providers_shared.dll": "ba00ea1ef846c9b909c7854bc56c51051a20f9773b3e1153dda118d4b85d0b93",
    "onnxruntime-LICENSE.txt": "c250d6278f0b47a6439fb7592b08b58a55eb9f535aa49a1db63211c3f982b674",
}
CRT = ["concrt140.dll", "msvcp140.dll", "msvcp140_1.dll", "msvcp140_2.dll", "msvcp140_atomic_wait.dll", "msvcp140_codecvt_ids.dll", "vcruntime140.dll", "vcruntime140_1.dll"]

def digest(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()

def verify(path, expected):
    if path.is_symlink() or not path.is_file() or digest(path) != expected:
        raise RuntimeError(f"Integrity check failed: {path.name}")
    return path

def fetch(cache, name, url=None, expected=None):
    if url is None:
        url, expected = PINS[name]
    target = cache / name
    if not target.exists():
        print(f"Downloading {name}", flush=True)
        partial = target.with_suffix(target.suffix + ".download")
        with urllib.request.urlopen(url, timeout=120) as response, partial.open("wb") as output:
            shutil.copyfileobj(response, output)
        if expected:
            verify(partial, expected)
        partial.replace(target)
    if expected:
        verify(target, expected)
    return target

def microsoft_signed(path):
    # Paths are arguments to a fixed PowerShell script, never interpolated as code.
    with tempfile.TemporaryDirectory(prefix="3drc-signature-") as folder:
        script = Path(folder) / "verify.ps1"
        script.write_text("param([string]$Target)\n$s=Get-AuthenticodeSignature -LiteralPath $Target; if ($s.Status -eq 'Valid' -and $s.SignerCertificate.Subject -match 'O=Microsoft Corporation') {exit 0}; exit 1", encoding="utf-8-sig")
        result = subprocess.run(["powershell.exe", "-NoProfile", "-NonInteractive", "-File", str(script), str(path)], capture_output=True)
    if result.returncode:
        raise RuntimeError(f"Microsoft signature validation failed: {path.name}")

def copy(source, payload, relative, expected=None):
    if expected:
        verify(source, expected)
    if source.is_symlink() or not source.is_file():
        raise RuntimeError(f"Invalid payload source: {source.name}")
    target = payload / relative
    target.parent.mkdir(parents=True, exist_ok=True)
    shutil.copyfile(source, target)

def verify_build_path_privacy(path):
    home = os.environ.get("USERPROFILE", "")
    if not home:
        raise RuntimeError("Cannot verify build path privacy without USERPROFILE")
    markers = []
    for value in [home, home.replace("\\", "/"), home.replace("\\", "\\\\")]:
        markers.extend([value.lower().encode("utf-8"), value.lower().encode("utf-16le")])
    tail = b""
    with path.open("rb") as stream:
        while block := stream.read(2 * 1024 * 1024):
            data = tail + block.lower()
            if any(marker in data for marker in markers):
                raise RuntimeError(f"Local build path found in {path.name}; rebuild with release privacy flags before packaging")
            tail = data[-4096:]

def ensure_same_source(build):
    # A dependency-warmed checkout can supply outputs only when runtime source is identical.
    if build == ROOT:
        return
    for folder in ["frontend/src", "frontend/src-tauri/src", "frontend/src-tauri/build", "frontend/src-tauri/templates", "llama-helper/src", "vendor/whisper-rs-sys"]:
        for path in (ROOT / folder).rglob("*"):
            if path.is_file() and not path.is_symlink():
                other = build / path.relative_to(ROOT)
                if not other.is_file() or path.read_bytes().replace(b"\r\n", b"\n") != other.read_bytes().replace(b"\r\n", b"\n"):
                    raise RuntimeError(f"Build source differs: {path.relative_to(ROOT)}")
    for name in ["Cargo.lock", "Cargo.toml", "llama-helper/Cargo.toml", "llama-helper/build.rs", "frontend/package.json", "frontend/pnpm-lock.yaml", "frontend/scripts/tauri-auto.js", "frontend/next.config.js", "frontend/src-tauri/Cargo.toml", "frontend/src-tauri/build.rs", "frontend/src-tauri/tauri.conf.json"]:
        a, b = ROOT / name, build / name
        if a.exists() and a.read_bytes().replace(b"\r\n", b"\n") != b.read_bytes().replace(b"\r\n", b"\n"):
            raise RuntimeError(f"Build configuration differs: {name}")

def verify_optional_vulkan_loader(executable):
    """Require the default GPU build without a mandatory Vulkan startup DLL."""
    vswhere = Path(os.environ["ProgramFiles(x86)"]) / "Microsoft Visual Studio/Installer/vswhere.exe"
    vs = Path(subprocess.check_output([str(vswhere), "-latest", "-products", "*", "-requires", "Microsoft.VisualStudio.Component.VC.Tools.x86.x64", "-property", "installationPath"], text=True).strip())
    tools = sorted((vs / "VC/Tools/MSVC").glob("*/bin/Hostx64/x64/dumpbin.exe"))
    if not tools:
        raise RuntimeError("Cannot verify optional Vulkan linkage without the Visual C++ tools")
    env = dict(os.environ, VSLANG="1033")
    report = subprocess.check_output([str(tools[-1]), "/nologo", "/dependents", str(executable)], text=True, env=env)
    startup, separator, delayed = report.partition("Image has the following delay load dependencies:")
    if not separator or "vulkan-1.dll" not in delayed.lower() or "vulkan-1.dll" in startup.lower():
        raise RuntimeError("Release must include Vulkan acceleration with delay-loaded Vulkan so CPU-only computers can start")

def nsis_quote(path):
    value = str(path)
    if '"' in value or "$" in value or "\n" in value:
        raise ValueError("Unsupported installer path")
    return value.replace("/", "\\")

def signing_arguments(path, config):
    powershell = Path(os.environ["SystemRoot"]) / "System32/WindowsPowerShell/v1.0/powershell.exe"
    return [str(powershell), "-NoProfile", "-NonInteractive", "-ExecutionPolicy", "RemoteSigned", "-File", str(ROOT / "installer/sign-windows.ps1"), "-ConfigPath", str(config), "-FilePath", str(path)]

def sign_executable(path, config):
    subprocess.run(signing_arguments(path, config), check=True)

def uninstaller_sign_command(config):
    arguments = signing_arguments("%1", config)
    # NSIS invokes system(); reject shell metacharacters in every supplied path.
    for argument in arguments[:-1]:
        if any(character in argument for character in "%!&|<>^'\r\n$"):
            raise ValueError("Unsupported character in signing command path")
    return subprocess.list2cmdline(arguments[:-1]) + ' "%1"'

def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--build-root", type=Path, default=ROOT)
    parser.add_argument("--cache", type=Path, default=ROOT.parent / "build-tools")
    parser.add_argument("--output", type=Path, default=ROOT / "release-artifacts")
    parser.add_argument("--check-only", action="store_true", help="Verify/stage prerequisites without creating an installer")
    parser.add_argument("--signing-config", type=Path, help="Sign owned binaries, uninstaller and setup with an approved signing identity")
    args = parser.parse_args()
    if os.name != "nt":
        raise RuntimeError("Build this installer on Windows.")
    build, cache, output = args.build_root.resolve(), args.cache.resolve(), args.output.resolve()
    signing_config = args.signing_config.resolve(strict=True) if args.signing_config else None
    if signing_config and args.output == ROOT / "release-artifacts":
        output = output / "signed"
    cache.mkdir(parents=True, exist_ok=True)
    output.mkdir(parents=True, exist_ok=True)
    ensure_same_source(build)
    version = json.loads((ROOT / "frontend/src-tauri/tauri.conf.json").read_text())["version"]
    installer = output / f"3DRC-Meetily-{version}-windows-x64-setup.exe"
    with tempfile.TemporaryDirectory(prefix="3drc-installer-", dir=output) as temporary:
        work = Path(temporary).resolve()
        assert work.parent == output and work.name.startswith("3drc-installer-")
        payload = work / "payload"
        payload.mkdir()
        native = build / "frontend/src-tauri"
        if not args.check_only:
            verify_optional_vulkan_loader(build / "target/release/meetily.exe")
            verify_build_path_privacy(build / "target/release/meetily.exe")
            verify_build_path_privacy(native / "binaries/llama-helper-x86_64-pc-windows-msvc.exe")
        copy(build / "target/release/meetily.exe", payload, "meetily.exe")
        copy(native / "binaries/llama-helper-x86_64-pc-windows-msvc.exe", payload, "llama-helper.exe")
        copy(native / "binaries/ffmpeg-x86_64-pc-windows-msvc.exe", payload, "ffmpeg.exe", FFMPEG_SHA)
        for name, expected in ORT.items():
            copy(native / "binaries/onnxruntime" / name, payload, name, expected)
        for template in sorted((ROOT / "frontend/src-tauri/templates").glob("*.json")):
            json.loads(template.read_text(encoding="utf-8"))
            copy(template, payload, "templates/" + template.name)
        copy(ROOT / "LICENSE.md", payload, "LICENSE.txt")
        copy(ROOT / "installer/THIRD-PARTY-NOTICES.md", payload, "THIRD-PARTY-NOTICES.md")
        copy(ROOT / "installer/licenses/ASH-LICENSE-MIT.txt", payload, "licenses/ASH-LICENSE-MIT.txt")
        copy(ROOT / "vendor/whisper-rs-sys/whisper.cpp/LICENSE", payload, "licenses/WHISPER-LICENSE.txt")

        codex = cache / "codex.exe"
        if not codex.exists():
            with zipfile.ZipFile(fetch(cache, "codex-x86_64-pc-windows-msvc.exe.zip")) as archive:
                entries = [item for item in archive.infolist() if PurePosixPath(item.filename).name == "codex-x86_64-pc-windows-msvc.exe"]
                if len(entries) != 1:
                    raise RuntimeError("Unexpected Codex archive")
                with archive.open(entries[0]) as src, codex.open("wb") as dst:
                    shutil.copyfileobj(src, dst)
        copy(codex, payload, "codex.exe", CODEX_SHA)
        # License from the same pinned upstream release source.
        codex_license = fetch(cache, "codex-0.177.4-LICENSE", "https://raw.githubusercontent.com/openai/codex/rust-v0.177.4/LICENSE")
        copy(codex_license, payload, "licenses/CODEX-LICENSE.txt")
        codex_notice = fetch(cache, "codex-0.177.4-NOTICE", "https://raw.githubusercontent.com/openai/codex/rust-v0.177.4/NOTICE")
        copy(codex_notice, payload, "licenses/CODEX-NOTICE.txt")
        ffmpeg_archive = fetch(cache, "ffmpeg-8.0.1-essentials_build.zip")
        with zipfile.ZipFile(ffmpeg_archive) as archive:
            for name in ["LICENSE", "README.txt"]:
                items = [item for item in archive.infolist() if PurePosixPath(item.filename).name == name]
                if len(items) != 1:
                    raise RuntimeError("FFmpeg license/build notice missing")
                target = payload / "licenses" / ("FFMPEG-" + name)
                target.parent.mkdir(exist_ok=True)
                target.write_bytes(archive.read(items[0]))

        # Extract only specifically selected files from checksum-pinned model/runtime archives.
        assets = json.loads((ROOT / "local-runtime/diarization/assets.json").read_text())
        for asset in assets:
            source = fetch(cache, "diarization-" + asset["name"], asset["url"], asset["sha256"])
            if asset["name"].endswith(".bz2"):
                with tarfile.open(source) as archive:
                    for member in archive.getmembers():
                        leaf = PurePosixPath(member.name).name
                        runtime = asset["name"].startswith("runtime")
                        keep = (runtime and (leaf == "sherpa-onnx-offline-speaker-diarization.exe" or leaf.endswith(".dll"))) or (not runtime and leaf in ["model.onnx", "LICENSE", "README.md"])
                        if keep and member.isfile():
                            target = payload / "diarization" / (leaf if runtime else "segmentation-" + leaf)
                            target.parent.mkdir(exist_ok=True)
                            with archive.extractfile(member) as src, target.open("wb") as dst:
                                shutil.copyfileobj(src, dst)
            else:
                copy(source, payload, "diarization/embedding.onnx", asset["sha256"])
        for name in ["SHERPA-LICENSE", "NEMO-LICENSE", "assets.json"]:
            copy(ROOT / "local-runtime/diarization" / name, payload, "diarization/" + name)

        # App-local MSVC runtime avoids a separate administrator-only prerequisite.
        vswhere = Path(os.environ["ProgramFiles(x86)"]) / "Microsoft Visual Studio/Installer/vswhere.exe"
        vs = Path(subprocess.check_output([str(vswhere), "-latest", "-products", "*", "-requires", "Microsoft.VisualStudio.Component.VC.Tools.x86.x64", "-property", "installationPath"], text=True).strip())
        crt_dirs = sorted((vs / "VC/Redist/MSVC").glob("*/x64/Microsoft.VC*.CRT"))
        if not crt_dirs:
            raise RuntimeError("Visual C++ redistributable files are missing")
        for name in CRT:
            source = crt_dirs[-1] / name
            microsoft_signed(source)
            copy(source, payload, name)
            copy(source, payload, "diarization/" + name)
        bootstrap = fetch(cache, "MicrosoftEdgeWebview2Setup.exe", "https://go.microsoft.com/fwlink/p/?LinkId=2124703")
        microsoft_signed(bootstrap)
        copy(bootstrap, payload, bootstrap.name)

        if args.check_only:
            print("Installer payload prerequisites verified; no setup executable created.")
            return

        if signing_config:
            # Sign copies only. Preserve third-party binaries and unsigned build outputs.
            sign_executable(payload / "meetily.exe", signing_config)
            sign_executable(payload / "llama-helper.exe", signing_config)

        files = sorted(path for path in payload.rglob("*") if path.is_file())
        manifest = {"product": "3DRC Meetily", "version": version, "files": [{"path": p.relative_to(payload).as_posix(), "bytes": p.stat().st_size, "sha256": digest(p)} for p in files]}
        manifest_path = output / "payload-manifest.json"
        manifest_path.write_text(json.dumps(manifest, indent=2) + "\n", encoding="utf-8")
        copy(manifest_path, payload, "payload-manifest.json")
        files.append(payload / "payload-manifest.json")
        install_lines, uninstall_lines = [], []
        directories = set()
        for path in files:
            relative = path.relative_to(payload)
            parent = "" if str(relative.parent) == "." else "\\" + nsis_quote(relative.parent)
            install_lines.extend([f'SetOutPath "$INSTDIR{parent}"', f'File "{nsis_quote(path)}"'])
            uninstall_lines.append(f'Delete "$INSTDIR\\{nsis_quote(relative)}"')
            for parent_path in relative.parents:
                if str(parent_path) != ".":
                    directories.add(parent_path)
        uninstall_lines.extend(f'RMDir "$INSTDIR\\{nsis_quote(p)}"' for p in sorted(directories, key=lambda p: len(p.parts), reverse=True))
        install_include, uninstall_include = work / "install.nsh", work / "uninstall.nsh"
        install_include.write_text("\n".join(install_lines), encoding="utf-8-sig")
        uninstall_include.write_text("\n".join(uninstall_lines), encoding="utf-8-sig")
        nsis_folder = cache / "nsis-3.11"
        makensis = nsis_folder / "nsis-3.11/makensis.exe"
        with zipfile.ZipFile(fetch(cache, "nsis-3.11.zip")) as archive:
            for info in archive.infolist():
                target = (nsis_folder / info.filename).resolve()
                if not target.is_relative_to(nsis_folder.resolve()):
                    raise RuntimeError("Invalid NSIS archive path")
            archive.extractall(nsis_folder)
        parameters = {"OUTPUT": installer, "VERSION": version, "ICON": ROOT / "frontend/src-tauri/icons/app_icon.ico", "LICENSE": ROOT / "LICENSE.md", "INSTALL_FILES": install_include, "UNINSTALL_FILES": uninstall_include}
        if signing_config:
            parameters["SIGN_COMMAND"] = uninstaller_sign_command(signing_config)
        subprocess.run([str(makensis), "/V2", *[f"/D{key}={value}" for key, value in parameters.items()], str(ROOT / "installer/windows.nsi")], check=True)
        if signing_config:
            sign_executable(installer, signing_config)
        checksum = digest(installer)
        (output / "SHA256SUMS.txt").write_text(f"{checksum}  {installer.name}\n{digest(manifest_path)}  {manifest_path.name}\n", encoding="ascii")
        print(f"Built {installer.name}: {installer.stat().st_size:,} bytes; SHA-256 {checksum}")

if __name__ == "__main__":
    main()
