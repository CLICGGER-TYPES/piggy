"""Release gate tests, runnable with python -m unittest discover -s scripts."""
from pathlib import Path
import codecs
import json
import os
import re
import struct
import subprocess
import tarfile
import tempfile
import unittest
import zipfile
from unittest.mock import patch

if __package__:
    from . import release
else:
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

    def test_index_signs_only_archives_and_windows_setup_and_verifies_final_json(self):
        for version, channel in (("0.1.5", "stable"), ("0.1.5-rc.2", "prerelease")):
            with (
                self.subTest(version=version), tempfile.TemporaryDirectory() as temp,
                patch.object(release, "DIST", Path(temp)),
                patch.object(release, "VERSION", version),
                patch.object(release, "TAG", f"v{version}"),
                patch.object(release, "PUBLIC", "ac" * 32),
                patch.dict(os.environ, PIGGY_FALLBACK_DOWNLOAD_URL=" https://pan.quark.cn/s/id "),
                patch.object(release, "verify_package") as verify_package,
                patch.object(release.subprocess, "check_output", return_value="sig\n") as sign,
                patch.object(release.subprocess, "run") as verify,
            ):
                dist = Path(temp)
                files = {name: release.paths(name)[1] for name in release.PLATFORMS}
                for platform, archive in files.items():
                    archive.write_bytes((platform + " archive").encode())
                installer = dist / f"Piggy-Setup-{version}-windows-x86_64.exe"
                installer.write_bytes(b"setup")
                (dist / "piggy-update-stale.exe").write_bytes(b"must not publish")
                checked = []

                def verify_candidate(args, *, check):
                    self.assertTrue(check)
                    self.assertEqual(args[0].stem, "verify-update-manifest")
                    self.assertEqual(args[2], release.PUBLIC)
                    checked.append(args[1].read_bytes())

                verify.side_effect = verify_candidate
                release.index(require_installer=True)
                latest = dist / "latest.json"
                self.assertEqual(checked, [latest.read_bytes()])
                self.assertNotIn(b"piggy-update-", latest.read_bytes())
                manifest = json.loads(latest.read_bytes())
                self.assertEqual(set(manifest), {"platforms"})
                self.assertEqual(set(manifest["platforms"]), set(files))
                self.assertEqual([c.args[0] for c in verify_package.call_args_list], list(files))
                self.assertEqual(sign.call_count, 3)
                for platform, archive in files.items():
                    entry = manifest["platforms"][platform]
                    self.assertNotIn("package", entry)
                    self.assertEqual(entry["version"], version)
                    self.assertEqual(entry["tag"], f"v{version}")
                    self.assertEqual(entry["channel"], channel)
                    artifacts = [(archive, entry, "archive")]
                    if platform == "windows-x86_64":
                        self.assertEqual(entry["pan_url"], "https://pan.quark.cn/s/id")
                        self.assertEqual(entry["pan_label"], "夸克网盘一键更新包（.exe）")
                        artifacts.append((installer, entry["installer"], "installer"))
                    else:
                        self.assertTrue({"installer", "pan_url", "pan_label"}.isdisjoint(entry))
                    for path, artifact, kind in artifacts:
                        self.assertEqual(artifact["kind"], kind)
                        self.assertTrue(artifact["url"].endswith(f"/v{version}/{path.name}"))
                        self.assertEqual(artifact["signature"], "sig")
                        self.assertEqual(artifact["size"], path.stat().st_size)
                        self.assertEqual(artifact["sha256"], release.sha(path))
                        self.assertIn(
                            [version, str(artifact["size"]), artifact["sha256"], channel,
                             f"v{version}", kind, artifact["url"]],
                            [call.args[0][1:] for call in sign.call_args_list],
                        )
                self.assertCountEqual(
                    (dist / "SHA256SUMS.txt").read_text().splitlines(),
                    [f"{release.sha(p)}  {p.name}" for p in [*files.values(), installer, latest]],
                )

    def test_local_index_can_omit_installer_but_publish_and_verification_fail_closed(self):
        with (
            tempfile.TemporaryDirectory() as temp,
            patch.object(release, "DIST", Path(temp)),
            patch.object(release, "verify_package"),
            patch.object(release.subprocess, "check_output", return_value="sig"),
            patch.object(release.subprocess, "run") as verify,
        ):
            with self.assertRaisesRegex(SystemExit, "Missing Windows installer"):
                release.index(require_installer=True)
            for platform in release.PLATFORMS:
                release.paths(platform)[1].write_bytes(b"archive")
            release.index()
            latest = Path(temp) / "latest.json"
            manifest = json.loads(latest.read_bytes())
            self.assertNotIn("installer", manifest["platforms"]["windows-x86_64"])
            release.installer_path().write_bytes(b"")
            with self.assertRaisesRegex(SystemExit, "Empty installer"):
                release.index()
            release.installer_path().write_bytes(b"setup")
            verify.side_effect = subprocess.CalledProcessError(1, "verify-update-manifest")
            with self.assertRaises(subprocess.CalledProcessError):
                release.index(require_installer=True)
            self.assertEqual(json.loads(latest.read_bytes()), manifest)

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


class WindowsSetup(unittest.TestCase):
    def test_iscc_path_fallback_and_missing_output(self):
        with (
            tempfile.TemporaryDirectory(prefix="Piggy test ") as temp,
            patch.dict(os.environ, {"ProgramFiles(x86)": temp}),
            patch.object(release, "DIST", Path(temp)),
            patch.object(release.shutil, "which", return_value="ISCC.exe") as which,
            patch.object(release.subprocess, "run"),
        ):
            self.assertEqual(release.find_iscc(), Path("ISCC.exe"))
            which.return_value = None
            with self.assertRaisesRegex(SystemExit, "Inno Setup 6"):
                release.find_iscc()
            compiler = Path(temp) / "Inno Setup 6/ISCC.exe"
            compiler.parent.mkdir()
            compiler.touch()
            self.assertEqual(release.find_iscc(), compiler)
            release.installer_path().write_bytes(b"stale")
            with self.assertRaisesRegex(SystemExit, "ISCC did not generate"):
                release.build_installer(Path(temp))
            self.assertEqual(release.installer_path().read_bytes(), b"stale")

    def test_installer_contract(self):
        raw = (release.ROOT / "scripts/windows/piggy-setup.iss").read_bytes()
        self.assertTrue(raw.startswith(codecs.BOM_UTF8))
        source = raw.decode("utf-8-sig")
        for directive in (
            "AppId={{8F6C2B54-3D71-4A1E-9E28-7B5D1C904A3F}",
            "PrivilegesRequired=lowest", r"DefaultDirName={localappdata}\Piggy\app",
            "UsePreviousAppDir=yes", "OutputDir={#OutputDir}", "OutputBaseFilename={#OutputBase}",
            "AppVersion={#AppVersion}", "[Messages]", "[Icons]", "[Run]", "postinstall",
            r"{#SourceDir}\*", "recursesubdirs", "{userdesktop}", "{userprograms}",
            r"{userappdata}\Piggy", "{src}", "piggy.save.json", "state.json", "room_layout.json",
            "ChangeFileExt(Name, '') + '.pre-{#AppVersion}'", "backups", "PrepareToInstall",
            "BackupSave(NativeSave)", "ImportLegacySave", "save-data", "piggy.install.ini",
            "RefreshAutostart", "taskkill", "/T", "/F", "piggy.exe", "piggy-gpui.exe",
            "piggy-room.exe", "piggy-scene.exe",
        ):
            with self.subTest(directive=directive):
                self.assertIn(directive, source, msg=f"Missing installer rule: {directive}")
        self.assertIn("立即启动桌面猪猪", source)
        prepare = source.split("function PrepareToInstall", 1)[1].split("except", 1)[0]
        self.assertLess(prepare.index("ClosePiggy;"), prepare.index("BackupSave(NativeSave)"))
        self.assertLess(prepare.index("BackupSave(NativeSave)"), prepare.index("ImportLegacySave;"))
        for language in re.findall(r'(?i)MessagesFile:\s*"([^"]+)"', source):
            self.assertEqual(language.lower(), "compiler:default.isl")
        self.assertNotRegex(source, r"(?im)^\s*(?:Type:|Name:).*\{localappdata\}\\Piggy")
        run_key = r"Software\Microsoft\Windows\CurrentVersion\Run"
        autostart = (release.ROOT / "apps/piggy-gpui/src/autostart.rs").read_text(encoding="utf-8")
        self.assertIn(run_key, autostart)
        self.assertIn(run_key, source)
        self.assertIn('set_string("Piggy"', autostart)
        self.assertIn("'Piggy'", source)
        self.assertIn("HKCU", source)

    def test_ci_requires_installer_and_publishes_exact_artifacts(self):
        workflow = (release.ROOT / ".github/workflows/release.yml").read_text(encoding="utf-8")
        self.assertIn("scripts/release.py index --require-installer", workflow)
        self.assertNotIn("piggy-update-", workflow)
        jobs = workflow.split("uses: softprops/action-gh-release@v2")[1:]
        self.assertTrue(jobs)
        for job in jobs:
            files = job.split("files: |", 1)[1]
            self.assertCountEqual(re.findall(r"(?m)^\s+(dist/\S+)$", files), [
                "dist/*.tar.gz", "dist/*.zip", "dist/Piggy-Setup-*.exe",
                "dist/latest.json", "dist/SHA256SUMS.txt",
            ])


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
                        metadata = destination / "furniture/meta/cozy_home.json"
                        metadata.write_bytes(metadata.read_bytes().replace(b"\n", b"\r\n"))
                    return result

                def compile_setup(args, *, check):
                    self.assertTrue(check)
                    self.assertEqual(args[0], Path("ISCC.exe"))
                    self.assertEqual(args[-1], release.ROOT / "scripts/windows/piggy-setup.iss")
                    self.assertTrue(args[-1].is_file())
                    defines = dict(arg[2:].split("=", 1) for arg in args[1:-1])
                    self.assertEqual(defines["AppVersion"], release.VERSION)
                    stage = Path(defines["SourceDir"])
                    folder, archive = release.paths(platform)
                    with zipfile.ZipFile(archive) as bundle:
                        for entry in bundle.namelist():
                            self.assertEqual(bundle.read(entry), (stage / Path(entry).relative_to(folder)).read_bytes())
                    (Path(defines["OutputDir"]) / (defines["OutputBase"] + ".exe")).write_bytes(b"setup")

                with (
                    patch.object(release, "DIST", root / "dist"),
                    patch.object(release, "PUBLIC", "ac" * 32),
                    patch.object(release.shutil, "copytree", side_effect=copytree_with_crlf),
                    patch.object(release, "binaries", return_value=files),
                    patch.object(release, "find_iscc", return_value=Path("ISCC.exe")),
                    patch.object(release.subprocess, "run", side_effect=compile_setup) as compiler,
                ):
                    release.package(platform)
                    release.verify_package(platform)
                    folder, archive = release.paths(platform)
                    outputs = [archive]
                    if suffix:
                        outputs.append(release.installer_path())
                    self.assertEqual(compiler.call_count, int(bool(suffix)))
                    self.assertCountEqual(release.DIST.iterdir(), outputs)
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
