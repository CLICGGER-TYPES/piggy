"""Build portable archives and the signed v2 executable index used by Piggy."""
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tarfile
import tempfile
import zipfile

ROOT = Path(__file__).resolve().parents[1]
DIST = ROOT / "dist"
VERSION = (ROOT / "VERSION").read_text().strip()
TAG = f"v{VERSION}"
PLATFORMS = {"linux-x86_64": "", "windows-x86_64": ".exe"}
PUBLIC = os.environ.get("PIGGY_RELEASE_PUBKEY_HEX", "").strip().lower()


def validate():
    if not re.fullmatch(r"[0-9]+\.[0-9]+\.[0-9]+", VERSION):
        raise SystemExit(f"Stable releases require a numeric VERSION, got {VERSION}")
    if os.getenv("GITHUB_REF_TYPE") == "tag" and os.getenv("GITHUB_REF_NAME") != TAG:
        raise SystemExit(f"Release tag must match {TAG}")
    if not re.fullmatch("[0-9a-f]{64}", PUBLIC):
        raise SystemExit("Set the PIGGY_RELEASE_PUBKEY_HEX repository variable")


def digest(stream):
    return hashlib.file_digest(stream, "sha256").hexdigest()


def sha(path):
    with path.open("rb") as stream:
        return digest(stream)


def paths(platform):
    suffix = PLATFORMS[platform]
    folder = f"piggy-{VERSION}-{platform}"
    archive = DIST / (folder + (".zip" if suffix else ".tar.gz"))
    payload = DIST / f"piggy-update-{VERSION}-{platform}{suffix}"
    return folder, archive, payload


def binaries(platform):
    ext = PLATFORMS[platform]
    return {
        f"piggy{ext}": ROOT / "target/release" / f"piggy{ext}",
        f"piggy-room{ext}": ROOT / "target/release" / f"piggy-room{ext}",
        f"libexec/piggy-scene{ext}": ROOT / "apps/piggy-scene/target/release" / f"piggy-scene{ext}",
    }


def package(platform):
    folder, archive, payload = paths(platform)
    DIST.mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory() as temp:
        stage = Path(temp) / folder
        (stage / "libexec").mkdir(parents=True)
        for name, source in binaries(platform).items():
            shutil.copy2(source, stage / name)
        for name in ("README.md", "LICENSE", "LICENSE-ASSETS.md", "LICENSE-noto-emoji.txt", "assets/pig.png"):
            (stage / name).parent.mkdir(exist_ok=True)
            shutil.copy2(ROOT / name, stage / name)
        shutil.copytree(ROOT / "docs/screenshots", stage / "docs/screenshots")
        shutil.copytree(ROOT / "apps/piggy-scene/assets", stage / "libexec/assets")
        if PUBLIC:
            (stage / "piggy.update.pub").write_text(PUBLIC + "\n", encoding="ascii")
        shutil.copyfile(stage / ("piggy" + PLATFORMS[platform]), payload)
        if archive.suffix == ".zip":
            with zipfile.ZipFile(archive, "w", zipfile.ZIP_DEFLATED) as bundle:
                for path in sorted(stage.rglob("*")):
                    if path.is_file():
                        bundle.write(path, path.relative_to(temp))
        else:
            with tarfile.open(archive, "w:gz") as bundle:
                bundle.add(stage, arcname=folder)


def verify_package(platform, expected):
    folder, archive, _ = paths(platform)
    if archive.suffix == ".zip":
        bundle = zipfile.ZipFile(archive)
        read = bundle.open
    else:
        bundle = tarfile.open(archive)
        read = bundle.extractfile
        for name in binaries(platform):
            if not bundle.getmember(f"{folder}/{name}").mode & 0o111:
                raise SystemExit(f"Missing executable bit on {name}")
    with bundle:
        for name in [*binaries(platform), "README.md", "LICENSE", "piggy.update.pub"]:
            with read(f"{folder}/{name}") as stream:
                if name == "piggy.update.pub":
                    if stream.read().decode("ascii").strip() != PUBLIC:
                        raise SystemExit("Archive uses the wrong update public key")
                elif name == "piggy" + PLATFORMS[platform]:
                    if digest(stream) != expected:
                        raise SystemExit("Update payload differs from packaged desktop")
                elif not stream.read(1):
                    raise SystemExit(f"Empty archive member {name}")


def index():
    repository = os.environ.get("GITHUB_REPOSITORY", "CLICGGER-TYPES/piggy")
    base = f"https://github.com/{repository}/releases/download/{TAG}"
    pan = os.getenv("PIGGY_FALLBACK_DOWNLOAD_URL", "").strip()
    platforms = {}
    assets = []
    for platform in PLATFORMS:
        _, archive, payload = paths(platform)
        size = payload.stat().st_size
        checksum = sha(payload)
        verify_package(platform, checksum)
        signature = subprocess.check_output([
            ROOT / "target/debug/examples/sign-update-manifest",
            VERSION, str(size), checksum, "stable", TAG,
        ], text=True).strip()
        manifest = dict(version=VERSION, channel="stable", tag=TAG,
                        url=f"{base}/{payload.name}", size=size,
                        sha256=checksum, signature=signature)
        if pan:
            manifest.update(pan_url=pan, pan_label="夸克网盘备用下载")
        platforms[platform] = manifest
        assets.extend([archive, payload])

    # Existing Linux clients consume the top level. New clients select by OS.
    latest = DIST / "latest.json"
    latest.write_text(json.dumps({**platforms["linux-x86_64"], "platforms": platforms},
                                 ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    (DIST / "SHA256SUMS.txt").write_text(
        "".join(f"{sha(path)}  {path.name}\n" for path in sorted([*assets, latest])),
        encoding="ascii",
    )


if __name__ == "__main__":
    match sys.argv[1:]:
        case ["validate"]:
            validate()
        case ["index"]:
            validate()
            index()
        case ["preview", platform] if platform in PLATFORMS:
            package(platform)
        case [platform] if platform in PLATFORMS:
            validate()
            package(platform)
        case _:
            raise SystemExit("usage: release.py validate|linux-x86_64|windows-x86_64|preview <platform>|index")
