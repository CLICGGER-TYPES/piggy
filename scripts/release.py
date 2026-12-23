"""Build portable archives, a Windows installer and Piggy's signed update index."""
import hashlib
import json
import mmap
import os
from pathlib import Path
import re
import shutil
import struct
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
MSVC_TARGET = "x86_64-pc-windows-msvc"
DYNAMIC_CRT = {"vcruntime140.dll", "vcruntime140_1.dll", "msvcp140.dll"}
PUBLIC = os.environ.get("PIGGY_RELEASE_PUBKEY_HEX", "").strip().lower()


def validate():
    if not re.fullmatch(r"[0-9]+\.[0-9]+\.[0-9]+(?:-[0-9A-Za-z-]+(?:\.[0-9A-Za-z-]+)*)?", VERSION):
        raise SystemExit(f"Invalid release VERSION: {VERSION}")
    if TAG != f"v{VERSION}":
        raise SystemExit("Release tag and VERSION do not match")
    if os.getenv("GITHUB_REF_TYPE") == "tag" and os.getenv("GITHUB_REF_NAME") != TAG:
        raise SystemExit(f"Release tag must match {TAG}")
    if not re.fullmatch("[0-9a-f]{64}", PUBLIC):
        raise SystemExit("Set the PIGGY_RELEASE_PUBKEY_HEX repository variable")


def digest(stream):
    return hashlib.file_digest(stream, "sha256").hexdigest()


def sha(path):
    with path.open("rb") as stream:
        return digest(stream)


def normalize_json_files(root):
    """Make copied JSON assets deterministic across checkout platforms."""
    for path in root.rglob("*.json"):
        path.write_bytes(path.read_bytes().replace(b"\r\n", b"\n"))


def paths(platform):
    suffix = PLATFORMS[platform]
    folder = f"piggy-{VERSION}-{platform}"
    archive = DIST / (folder + (".zip" if suffix else ".tar.gz"))
    return folder, archive


def installer_path():
    return DIST / f"Piggy-Setup-{VERSION}-windows-x86_64.exe"


def find_iscc():
    compiler = shutil.which("iscc")
    if compiler:
        return Path(compiler)
    program_files = os.getenv("ProgramFiles(x86)", r"C:\Program Files (x86)")
    fallback = Path(program_files) / "Inno Setup 6" / "ISCC.exe"
    if not fallback.is_file():
        raise SystemExit(f"Install Inno Setup 6: ISCC.exe not in PATH or at {fallback}")
    return fallback


def build_installer(stage):
    output = installer_path()
    # A stale installer must never satisfy a successful but empty compiler run.
    with tempfile.TemporaryDirectory(dir=DIST) as temp:
        target = Path(temp).resolve()
        subprocess.run([
            find_iscc(),
            f"/DAppVersion={VERSION}",
            f"/DSourceDir={stage.resolve()}",
            f"/DOutputDir={target}",
            f"/DOutputBase={output.stem}",
            ROOT / "scripts/windows/piggy-setup.iss",
        ], check=True)
        generated = target / output.name
        if not generated.is_file() or not generated.stat().st_size:
            raise SystemExit(f"ISCC did not generate {output.name}")
        generated.replace(output)


def binaries(platform):
    ext = PLATFORMS[platform]

    def binary(root, name):
        target = root / "target"
        if platform == "windows-x86_64":
            path = target / MSVC_TARGET / "release" / (name + ext)
            if path.is_file():
                return path
        return target / "release" / (name + ext)

    return {
        f"piggy{ext}": binary(ROOT, "piggy"),
        f"piggy-room{ext}": binary(ROOT, "piggy-room"),
        f"libexec/piggy-scene{ext}": binary(ROOT / "apps/piggy-scene", "piggy-scene"),
    }


def pe_imports(data):
    """Read normal and delay-load DLL names from an AMD64 PE32+ image."""
    def u32(offset):
        return struct.unpack_from("<I", data, offset)[0]

    pe = u32(0x3C)
    signature, machine, count, optional_size = struct.unpack_from("<4sHH12xH", data, pe)
    optional = pe + 24
    if (data[:2] != b"MZ" or signature != b"PE\0\0" or machine != 0x8664
            or struct.unpack_from("<H", data, optional)[0] != 0x20B):
        raise ValueError("expected an x86-64 PE32+ executable")
    directories = u32(optional + 108)
    if directories < 2 or optional_size < 112 + 8 * directories:
        raise ValueError("invalid PE data directories")
    sections = [struct.unpack_from("<III", data, optional + optional_size + 40 * i + 12)
                for i in range(count)]

    def file_offset(rva, size):
        for base, length, start in sections:
            if base <= rva and rva + size <= base + length:
                offset = start + rva - base
                if offset + size <= len(data):
                    return offset
        raise ValueError(f"unmapped PE address {rva:#x}")

    imports = set()
    for index, stride, name_offset in ((1, 20, 12), (13, 32, 4)):
        if index >= directories:
            continue
        rva, size = struct.unpack_from("<II", data, optional + 112 + 8 * index)
        if index == 13 and not (rva or size):
            continue
        table = file_offset(rva, size)
        for pos in range(table, table + size - stride + 1, stride):
            if not any(data[pos:pos + stride]):
                break
            name = file_offset(u32(pos + name_offset), 1)
            end = data.find(b"\0", name, name + 512)
            if end <= name:
                raise ValueError("invalid DLL name")
            imports.add(data[name:end].decode("ascii").lower())
        else:
            raise ValueError("unterminated import table")
    if not imports:
        raise ValueError("empty import table")
    return imports


def check_windows_imports(path):
    try:
        with path.open("rb") as stream, mmap.mmap(stream.fileno(), 0, access=mmap.ACCESS_READ) as data:
            forbidden = pe_imports(data) & DYNAMIC_CRT
    except (OSError, ValueError, struct.error) as error:
        raise SystemExit(f"Cannot inspect {path.name}: {error}") from error
    if forbidden:
        raise SystemExit(f"{path.name} imports {', '.join(sorted(forbidden))}. "
                         f"Rebuild with --target {MSVC_TARGET} and +crt-static.")


def package(platform, *, preview=False):
    folder, archive = paths(platform)
    DIST.mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory() as temp:
        stage = Path(temp) / folder
        (stage / "libexec").mkdir(parents=True)
        for name, source in binaries(platform).items():
            shutil.copy2(source, stage / name)
            if platform == "windows-x86_64":
                check_windows_imports(stage / name)
        for name in ("README.md", "LICENSE", "LICENSE-ASSETS.md", "LICENSE-noto-emoji.txt", "assets/pig.png"):
            (stage / name).parent.mkdir(exist_ok=True)
            shutil.copy2(ROOT / name, stage / name)
        shutil.copy2(ROOT / "crates/piggy-ui/assets/LICENSE-NOTO-COLOR-EMOJI", stage)
        shutil.copytree(ROOT / "assets/wardrobe", stage / "assets/wardrobe")
        wardrobe_manifest = stage / "assets/wardrobe/manifest.json"
        wardrobe_manifest.write_bytes(wardrobe_manifest.read_bytes().replace(b"\r\n", b"\n"))
        shutil.copytree(ROOT / "assets/extensions", stage / "assets/extensions")
        shutil.copytree(ROOT / "docs/screenshots", stage / "docs/screenshots")
        shutil.copytree(ROOT / "apps/piggy-scene/assets", stage / "libexec/assets")
        normalize_json_files(stage / "libexec/assets/furniture")
        if PUBLIC:
            (stage / "piggy.update.pub").write_text(PUBLIC + "\n", encoding="ascii")
        if archive.suffix == ".zip":
            with zipfile.ZipFile(archive, "w", zipfile.ZIP_DEFLATED) as bundle:
                for path in sorted(stage.rglob("*")):
                    if path.is_file():
                        bundle.write(path, path.relative_to(temp))
            if not preview:
                build_installer(stage)
        else:
            executable_members = {f"{folder}/{name}" for name in binaries(platform)}

            def tar_filter(info):
                if info.name in executable_members:
                    info.mode |= 0o755
                return info

            with tarfile.open(archive, "w:gz") as bundle:
                bundle.add(stage, arcname=folder, filter=tar_filter)


def verify_package(platform):
    folder, archive = paths(platform)
    if archive.suffix == ".zip":
        bundle = zipfile.ZipFile(archive)
        read = bundle.open
    else:
        bundle = tarfile.open(archive)
        read = bundle.extractfile
    with bundle:
        if archive.suffix != ".zip":
            for name in binaries(platform):
                if not bundle.getmember(f"{folder}/{name}").mode & 0o111:
                    raise SystemExit(f"Missing executable bit on {name}")
        wardrobe = ROOT / "assets/wardrobe"
        manifest = json.loads((wardrobe / "manifest.json").read_text(encoding="utf-8"))
        resources = {"manifest.json"} | {
            part[field] for part in manifest["parts"]
            for field in ("asset", "blink_asset") if part.get(field)
        }
        for asset in sorted(resources):
            with read(f"{folder}/assets/wardrobe/{asset}") as stream:
                if asset.endswith(".json"):
                    actual = hashlib.sha256(stream.read().replace(b"\r\n", b"\n")).hexdigest()
                    expected_hash = hashlib.sha256((wardrobe / asset).read_bytes().replace(b"\r\n", b"\n")).hexdigest()
                    if actual != expected_hash:
                        raise SystemExit(f"Wardrobe asset mismatch: {asset}")
                elif digest(stream) != sha(wardrobe / asset):
                    raise SystemExit(f"Wardrobe asset mismatch: {asset}")
        extensions = ROOT / "assets/extensions"
        for asset in (
            "farm/bg-big-day-sunny.webp", "farm/ui-big-toolbar.webp",
            "farm/big-plot-dry.webp", "mine/ui-main.webp", "mine/tool-cart.webp",
        ):
            source = extensions / asset
            if not source.is_file():
                raise SystemExit(f"Missing extension asset: {asset}")
            with read(f"{folder}/assets/extensions/{asset}") as stream:
                if digest(stream) != sha(source):
                    raise SystemExit(f"Extension asset mismatch: {asset}")
        furniture_source = ROOT / "apps/piggy-scene/assets/furniture"
        if furniture_source.is_dir():
            for source in sorted(path for path in furniture_source.rglob("*") if path.is_file()):
                relative = source.relative_to(furniture_source)
                member = f"{folder}/libexec/assets/furniture/{relative.as_posix()}"
                with read(member) as stream:
                    if relative.suffix.lower() == ".json":
                        actual = stream.read().replace(b"\r\n", b"\n")
                        expected_catalog = source.read_bytes().replace(b"\r\n", b"\n")
                        if actual != expected_catalog:
                            raise SystemExit(f"Furniture catalog mismatch: {relative}")
                    elif digest(stream) != sha(source):
                        raise SystemExit(f"Furniture asset mismatch: {relative}")
        for name in [*binaries(platform), "README.md", "LICENSE", "LICENSE-NOTO-COLOR-EMOJI",
                     "libexec/assets/NotoSansSC-subset.ttf", "piggy.update.pub"]:
            with read(f"{folder}/{name}") as stream:
                if name == "piggy.update.pub":
                    if stream.read().decode("ascii").strip() != PUBLIC:
                        raise SystemExit("Archive uses the wrong update public key")
                elif not stream.read(1):
                    raise SystemExit(f"Empty archive member {name}")


def index(*, require_installer=False):
    repository = os.environ.get("GITHUB_REPOSITORY", "CLICGGER-TYPES/piggy")
    base = f"https://github.com/{repository}/releases/download/{TAG}"
    pan = os.getenv("PIGGY_FALLBACK_DOWNLOAD_URL", "").strip()
    platforms = {}
    checksums = {}
    examples = ROOT / "target/debug/examples"
    suffix = ".exe" if os.name == "nt" else ""
    signer = examples / f"sign-update-manifest{suffix}"
    verifier = examples / f"verify-update-manifest{suffix}"
    channel = "prerelease" if "-" in VERSION else "stable"
    installer = installer_path()
    if require_installer and not installer.is_file():
        raise SystemExit(f"Missing Windows installer: {installer.name}")

    def sign(path, kind):
        size = path.stat().st_size
        if not size:
            raise SystemExit(f"Empty {kind}: {path.name}")
        checksum = sha(path)
        url = f"{base}/{path.name}"
        signature = subprocess.check_output([
            signer, VERSION, str(size), checksum, channel, TAG, kind, url,
        ], text=True).strip()
        checksums[path.name] = checksum
        return dict(kind=kind, url=url, size=size, sha256=checksum, signature=signature)

    for platform in PLATFORMS:
        _, archive = paths(platform)
        verify_package(platform)
        manifest = dict(version=VERSION, channel=channel, tag=TAG, **sign(archive, "archive"))
        if platform == "windows-x86_64":
            if installer.is_file():
                manifest["installer"] = sign(installer, "installer")
            if pan:
                manifest.update(pan_url=pan, pan_label="夸克网盘一键更新包（.exe）")
        platforms[platform] = manifest

    latest = DIST / "latest.json"
    with tempfile.TemporaryDirectory(dir=DIST) as temp:
        candidate = Path(temp) / latest.name
        candidate.write_text(json.dumps({"platforms": platforms}, ensure_ascii=False, indent=2)
                             + "\n", encoding="utf-8")
        subprocess.run([verifier, candidate, PUBLIC], check=True)
        candidate.replace(latest)
    checksums[latest.name] = sha(latest)
    (DIST / "SHA256SUMS.txt").write_text(
        "".join(f"{digest}  {name}\n" for name, digest in sorted(checksums.items())),
        encoding="ascii",
    )


if __name__ == "__main__":
    match sys.argv[1:]:
        case ["validate"]:
            validate()
        case ["index"] | ["index", "--require-installer"]:
            validate()
            index(require_installer="--require-installer" in sys.argv)
        case ["preview", platform] if platform in PLATFORMS:
            package(platform, preview=True)
        case [platform] if platform in PLATFORMS:
            validate()
            package(platform)
        case _:
            raise SystemExit("usage: release.py validate|linux-x86_64|windows-x86_64|preview <platform>|index [--require-installer]")
