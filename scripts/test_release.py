"""Release gate tests, runnable with python -m unittest discover -s scripts."""
from pathlib import Path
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
                with patch.object(release, "DIST", root / "dist"), \
                        patch.object(release, "PUBLIC", "ac" * 32), \
                        patch.object(release, "binaries", return_value=files):
                    release.package(platform)
                    release.verify_package(platform, release.sha(binary))
                    folder, archive, _ = release.paths(platform)
                    source_root = release.ROOT / "assets/extensions"
                    expected = sorted(path.relative_to(source_root) for path in source_root.rglob("*.webp"))
                    if archive.suffix == ".zip":
                        with zipfile.ZipFile(archive) as bundle:
                            members = {Path(name).relative_to(folder) for name in bundle.namelist()}
                            for path in expected:
                                member = Path("assets/extensions") / path
                                self.assertIn(member, members)
                                self.assertEqual(bundle.read(f"{folder}/{member}"), (source_root / path).read_bytes())
                    else:
                        with tarfile.open(archive) as bundle:
                            members = {Path(item.name).relative_to(folder) for item in bundle.getmembers()}
                            for path in expected:
                                member = Path("assets/extensions") / path
                                self.assertIn(member, members)
                                self.assertEqual(bundle.extractfile(f"{folder}/{member}").read(), (source_root / path).read_bytes())
