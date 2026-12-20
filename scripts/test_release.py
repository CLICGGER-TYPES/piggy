"""Release gate tests, runnable with python -m unittest discover -s scripts."""
from pathlib import Path
import json
import os
import struct
import tarfile
import tempfile
import unittest
import zipfile
from unittest.mock import patch

import release


def image(dll, delay=False):
    # One section at RVA 0x1000, file offset 0x200. Include an unrelated
    # forbidden string to ensure the check reads descriptors, not raw bytes.
    data = bytearray(1024)
    data[:2] = b"MZ"
    struct.pack_into("<I", data, 0x3C, 0x80)
    struct.pack_into("<4sHH12xH", data, 0x80, b"PE\0\0", 0x8664, 1, 240)
    struct.pack_into("<H", data, 0x98, 0x20B)
    struct.pack_into("<I", data, 0x98 + 108, 16)
    struct.pack_into("<III", data, 0x98 + 240 + 12, 0x1000, 512, 512)
    struct.pack_into("<II", data, 0x98 + 112 + 8, 0x1000, 40)
    struct.pack_into("<I", data, 0x200 + 12, 0x1100)
    if delay:
        struct.pack_into("<II", data, 0x98 + 112 + 13 * 8, 0x1040, 64)
        struct.pack_into("<II", data, 0x240, 1, 0x1140)
    struct.pack_into("<32s", data, 0x300, b"kernel32.dll" if delay else dll)
    struct.pack_into("<32s", data, 0x340, dll if delay else b"VCRUNTIME140.dll")
    return data


class WindowsImports(unittest.TestCase):
    def test_gate(self):
        with tempfile.TemporaryDirectory() as temp:
            exe = Path(temp) / "piggy.exe"
            exe.write_bytes(image(b"KERNEL32.dll"))
            release.check_windows_imports(exe)
            for dll in release.DYNAMIC_CRT:
                for delay in (False, True):
                    exe.write_bytes(image(dll.upper().encode(), delay))
                    with self.assertRaisesRegex(SystemExit, dll):
                        release.check_windows_imports(exe)
            exe.write_bytes(image(b"kernel32.dll")[:540])
            with self.assertRaisesRegex(SystemExit, "Cannot inspect piggy.exe"):
                release.check_windows_imports(exe)


class ReleaseChannels(unittest.TestCase):
    def test_validate_accepts_stable_and_rc_tags_only_when_matching(self):
        with patch.object(release, "PUBLIC", "ab" * 32), patch.dict(os.environ, {}, clear=True):
            for version in ("0.1.5", "0.1.5-rc.2", "0.1.5-beta.1"):
                with self.subTest(version=version), patch.object(release, "VERSION", version), patch.object(release, "TAG", f"v{version}"):
                    release.validate()
            for version, tag in (("0.1.5", "v0.1.5-rc.2"), ("0.1.5-rc.2", "v0.1.5")):
                with self.subTest(version=version, tag=tag), patch.object(release, "VERSION", version), patch.object(release, "TAG", tag):
                    with self.assertRaises(SystemExit):
                        release.validate()

    def test_index_emits_signed_archive_package_for_each_platform(self):
        for version, channel in (("0.1.5", "stable"), ("0.1.5-rc.2", "prerelease")):
            with self.subTest(version=version), tempfile.TemporaryDirectory() as temp, (
                patch.object(release, "DIST", Path(temp))
            ), patch.object(release, "VERSION", version), patch.object(
                release, "TAG", f"v{version}"
            ), patch.object(release, "verify_package"), patch(
                "release.subprocess.check_output", return_value="sig\n"
            ) as sign:
                dist = Path(temp)
                for platform in release.PLATFORMS:
                    _, archive, payload = release.paths(platform)
                    archive.write_bytes((platform + " archive").encode())
                    payload.write_bytes((platform + " binary").encode())
                release.index()
                latest = json.loads((dist / "latest.json").read_text(encoding="utf-8"))
                sums = (dist / "SHA256SUMS.txt").read_text().splitlines()
                self.assertEqual(len(sums), 5)
                self.assertEqual(sign.call_count, 4)
                for platform in release.PLATFORMS:
                    _, archive, payload = release.paths(platform)
                    entry = latest["platforms"][platform]
                    self.assertEqual(entry["channel"], channel)
                    self.assertEqual(entry["sha256"], release.sha(payload))
                    package = entry["package"]
                    self.assertEqual(package["kind"], "archive")
                    self.assertTrue(package["url"].endswith("/" + archive.name))
                    self.assertEqual(package["signature"], "sig")
                    self.assertEqual(package["size"], archive.stat().st_size)
                    self.assertEqual(package["sha256"], release.sha(archive))
                    self.assertIn(
                        [version, str(package["size"]), package["sha256"], channel,
                         f"v{version}", "archive", package["url"]],
                        [call.args[0][1:] for call in sign.call_args_list],
                    )
                    for path in (archive, payload, dist / "latest.json"):
                        self.assertIn(f"{release.sha(path)}  {path.name}", sums)

    def test_package_checks_each_staged_binary_and_prefers_explicit_target(self):
        with tempfile.TemporaryDirectory() as temp, patch.object(release, "ROOT", Path(temp)):
            platform = "windows-x86_64"
            for name, legacy in release.binaries(platform).items():
                legacy.parent.mkdir(parents=True, exist_ok=True)
                legacy.write_bytes(image(b"KERNEL32.dll"))
                target = legacy.parents[1] / release.MSVC_TARGET / "release" / legacy.name
                target.parent.mkdir(parents=True, exist_ok=True)
                target.write_bytes(image(b"MSVCP140.dll"))
                with patch.object(release, "DIST", Path(temp) / "dist"):
                    with self.assertRaisesRegex(SystemExit, legacy.name + " imports msvcp140.dll"):
                        release.package(platform)
                target.unlink()
                self.assertEqual(release.binaries(platform)[name], legacy)


class WardrobePackaging(unittest.TestCase):
    def test_portable_archives_contain_every_wardrobe_and_extension_layer(self):
        for platform, suffix in release.PLATFORMS.items():
            with self.subTest(platform=platform), tempfile.TemporaryDirectory() as temp:
                root = Path(temp)
                binary = root / ("fixture" + suffix)
                binary.write_bytes(image(b"KERNEL32.dll") if suffix else b"test fixture")
                binary.chmod(0o755)
                files = dict.fromkeys(release.binaries(platform), binary)
                copytree = release.shutil.copytree

                def copytree_with_crlf(source, destination, *args, **kwargs):
                    result = copytree(source, destination, *args, **kwargs)
                    furniture = release.ROOT / "apps/piggy-scene/assets"
                    if source == furniture:
                        metadata = destination / "furniture/meta/dreamy_cute.json"
                        metadata.write_bytes(metadata.read_bytes().replace(b"\n", b"\r\n"))
                    return result

                with patch.object(release, "DIST", root / "dist"), \
                        patch.object(release, "PUBLIC", "ac" * 32), \
                        patch.object(release.shutil, "copytree", side_effect=copytree_with_crlf), \
                        patch.object(release, "binaries", return_value=files):
                    release.package(platform)
                    release.verify_package(platform, release.sha(binary))
                    folder, archive, _ = release.paths(platform)
                    source_root = release.ROOT / "assets/extensions"
                    expected = sorted(path.relative_to(source_root) for path in source_root.rglob("*.webp"))
                    furniture_root = release.ROOT / "apps/piggy-scene/assets/furniture"
                    furniture_files = (sorted(path.relative_to(furniture_root) for path in furniture_root.rglob("*") if path.is_file())
                                       if furniture_root.is_dir() else [])
                    if archive.suffix == ".zip":
                        with zipfile.ZipFile(archive) as bundle:
                            members = {Path(name).relative_to(folder) for name in bundle.namelist()}
                            for path in expected:
                                member = Path("assets/extensions") / path
                                self.assertIn(member, members)
                                self.assertEqual(bundle.read(f"{folder}/{member.as_posix()}"), (source_root / path).read_bytes())
                            for path in furniture_files:
                                member = Path("libexec/assets/furniture") / path
                                self.assertIn(member, members)
                                actual = bundle.read(f"{folder}/{member.as_posix()}")
                                expected_bytes = (furniture_root / path).read_bytes()
                                if path.suffix.lower() == ".json":
                                    expected_bytes = expected_bytes.replace(b"\r\n", b"\n")
                                self.assertEqual(actual, expected_bytes)
                    else:
                        with tarfile.open(archive) as bundle:
                            members = {Path(item.name).relative_to(folder) for item in bundle.getmembers()}
                            for path in expected:
                                member = Path("assets/extensions") / path
                                self.assertIn(member, members)
                                self.assertEqual(bundle.extractfile(f"{folder}/{member.as_posix()}").read(), (source_root / path).read_bytes())
                            for path in furniture_files:
                                member = Path("libexec/assets/furniture") / path
                                self.assertIn(member, members)
                                actual = bundle.extractfile(f"{folder}/{member.as_posix()}").read()
                                expected_bytes = (furniture_root / path).read_bytes()
                                if path.suffix.lower() == ".json":
                                    expected_bytes = expected_bytes.replace(b"\r\n", b"\n")
                                self.assertEqual(actual, expected_bytes)
