"""Synthetic, stdlib-only packager tests; no project scripts are run."""
import hashlib
import importlib.util
import json
import os
from pathlib import Path
import plistlib
import stat
import struct
import subprocess
import sys
import tempfile
import unittest
from unittest import mock

PACKAGE_PATH = Path(__file__).resolve().parents[1] / "macos" / "package.py"


def load_package():
    spec = importlib.util.spec_from_file_location("macos_package_under_test", PACKAGE_PATH)
    assert spec is not None and spec.loader is not None
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


class InterfaceTests(unittest.TestCase):
    def test_assembly_api_exists(self):
        package = load_package()
        self.assertTrue(callable(package.assemble))
        self.assertTrue(issubclass(package.PackagingError, Exception))


# This independent inventory is pinned to the approved public payload contract.
MODULES = (
    "__init__.py", "checkpoint.py", "data.py", "features.py", "garment.py",
    "generate.py", "gestures.py", "live.py", "model.py",
)
GESTURES = (
    "heart-cheek", "heart-send", "heart", "hem", "wave-both", "wave-high",
    "wave-left", "wave",
)
ALICE = ("Alice.Chan.Uniform.ver.1.0.2.vrm", "LICENSE.md", "UPSTREAM-README.md", "ADAPTATION.md")
MODEL = ("LICENSE", "NOTICE", "README.md", "openani_producer.py", "rig.py", "rig-track.npz")
WEIGHTS = ("openani-1-body.safetensors", "openani-1-face.safetensors")
APP = Path("OpenANImates macOS.app")
RESOURCES = APP / "Contents/Resources"
EXECUTABLES = APP / "Contents/MacOS"


class PackagerTests(unittest.TestCase):
    def setUp(self):
        scratch = os.environ.get("OPENANIMATES_TEST_TMP") or os.environ.get("TMPDIR") or str(Path.cwd())
        temporary = tempfile.TemporaryDirectory(prefix="packager-fixture-", dir=scratch)
        self.addCleanup(temporary.cleanup)
        self.root = Path(temporary.name)
        self.source = self.root / "исходник с пробелами"
        self.weights = self.root / "веса с пробелами"
        self.binary = self.root / "Rust fixture (NOT a real app)"
        self.output = self.root / "готовый kit"
        self.package = load_package()
        self.expected = {}
        files = {
            "macos/OpenANImates": EXECUTABLES / "OpenANImates",
            "macos/launch.py": RESOURCES / "launch.py",
            "macos/install.py": Path("install.py"),
            "macos/Install.command": Path("Install.command"),
            "macos/README-INSTALL.md": Path("README-INSTALL.md"),
            "macos/RELEASE-NOTES.md": Path("RELEASE-NOTES.md"),
        }
        for name in ("LICENSE", "THIRD_PARTY_LICENSES.txt"):
            files[name] = RESOURCES / name
        for name in ALICE:
            relative = Path("assets/characters/alice-chan") / name
            files[relative.as_posix()] = RESOURCES / relative
        for name in MODEL:
            relative = Path("models/openani-1") / name
            files[relative.as_posix()] = RESOURCES / relative
        for name in MODULES:
            relative = Path("models/openani-1/openani") / name
            files[relative.as_posix()] = RESOURCES / relative
        for name in GESTURES:
            relative = Path("models/openani-1/gesture-clips") / name / "motion.npz"
            files[relative.as_posix()] = RESOURCES / relative
        for source_path, destination in files.items():
            contents = ("# SYNTHETIC FIXTURE: " + source_path + "\n").encode("utf-8")
            self.write(self.source / source_path, contents)
            self.expected[destination.as_posix()] = contents
        lock = b"# SYNTHETIC empty lock; no dependencies installed\n"
        self.write(self.source / "macos/requirements.lock.txt", lock)
        self.expected["requirements.lock.txt"] = lock
        self.expected[(RESOURCES / "requirements.lock.txt").as_posix()] = lock
        for name in ("LICENSE", "THIRD_PARTY_LICENSES.txt"):
            self.expected[name] = (self.source / name).read_bytes()
        for name in WEIGHTS:
            contents = ("SYNTHETIC WEIGHT " + name).encode("ascii")
            self.write(self.weights / name, contents)
            self.expected[(RESOURCES / "models/openani-1" / name).as_posix()] = contents
        # Thin arm64 MH_EXECUTE header, deliberately not a runnable application.
        binary = struct.pack("<8I", 0xFEEDFACF, 0x0100000C, 0, 2, 0, 0, 0, 0)
        self.write(self.binary, binary)
        self.expected[(EXECUTABLES / "openanimates-desktop").as_posix()] = binary

    @staticmethod
    def write(path, contents):
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(contents)

    def assemble(self, **overrides):
        arguments = dict(source=self.source, binary=self.binary, weights=self.weights,
                         output=self.output, no_sign=True)
        arguments.update(overrides)
        return self.package.assemble(**arguments)

    def assert_payload(self, output):
        actual = {p.relative_to(output).as_posix(): p for p in output.rglob("*") if p.is_file()}
        self.assertEqual(set(actual), set(self.expected) | {
            (APP / "Contents/Info.plist").as_posix(), "manifest.json"})
        for relative, contents in self.expected.items():
            self.assertEqual(actual[relative].read_bytes(), contents, relative)
        self.assertFalse(any(p.is_symlink() for p in output.rglob("*")))
        executable = {
            (EXECUTABLES / "OpenANImates").as_posix(),
            (EXECUTABLES / "openanimates-desktop").as_posix(), "Install.command",
        }
        for relative, path in actual.items():
            self.assertEqual(stat.S_IMODE(path.stat().st_mode),
                             0o755 if relative in executable else 0o644, relative)
        manifest = json.loads(actual["manifest.json"].read_text("utf-8"))
        self.assertEqual(manifest["version"], "0.0.1-macos-preview.1")
        self.assertEqual(manifest["upstream_commit"], "3d9475d40e8dac9f574f5fe17c898b5f8a362b4c")
        self.assertEqual(manifest["signing"], "unsigned-test-only")
        expected_records = [dict(path=relative, mode=format(stat.S_IMODE(path.stat().st_mode), "04o"),
                                 size=path.stat().st_size, sha256=hashlib.sha256(path.read_bytes()).hexdigest())
                            for relative, path in sorted(actual.items()) if relative != "manifest.json"]
        self.assertEqual(manifest["files"], expected_records)
        self.assertNotIn(str(self.root), actual["manifest.json"].read_text("utf-8"))
        plist = plistlib.loads(actual[(APP / "Contents/Info.plist").as_posix()].read_bytes())
        self.assertEqual(plist["CFBundleIdentifier"], "io.github.astralvoid736.openanimates.macos")
        self.assertEqual(plist["CFBundleExecutable"], "OpenANImates")
        self.assertEqual(plist["CFBundleName"], "OpenANImates macOS")
        self.assertEqual(plist["CFBundleShortVersionString"], "0.0.1")
        self.assertEqual(plist["CFBundleVersion"], "1")
        self.assertEqual(plist["CFBundlePackageType"], "APPL")
        self.assertEqual(plist["LSMinimumSystemVersion"], "15.0")
        self.assertIs(plist["NSHighResolutionCapable"], True)
        self.assertIn("only", plist["NSMicrophoneUsageDescription"].lower())
        self.assertIn("start", plist["NSMicrophoneUsageDescription"].lower())

    def test_unlisted_files_and_runtime_state_are_not_copied(self):
        extras = (
            ".env", "config.json", ".venv/bin/python", "macos/private.py",
            "assets/characters/alice-chan/other.vrm", "models/openani-1/benchmark.py",
            "models/openani-1/openani/private.py", "models/openani-1/openani/__pycache__/live.pyc",
            "models/openani-1/gesture-clips/private/motion.npz", "models/openani-1/.cache/private",
        )
        for relative in extras:
            self.write(self.source / relative, b"PRIVATE SYNTHETIC EXTRA - MUST NOT SHIP")
        self.write(self.weights / "unreviewed.safetensors", b"extra")
        (self.source / "unlisted-link").symlink_to(self.root / "nonexistent")
        self.assemble()
        self.assert_payload(self.output)

    def test_every_missing_required_input_is_rejected_before_output_creation(self):
        originals = sorted(p for p in self.source.rglob("*") if p.is_file())
        originals.extend(self.weights / name for name in WEIGHTS)
        originals.append(self.binary)
        for index, original in enumerate(originals):
            with self.subTest(input=original.relative_to(self.root).as_posix()):
                contents = original.read_bytes()
                original.unlink()
                destination = self.root / ("missing-input-kit-" + str(index))
                refused = False
                try:
                    self.assemble(output=destination)
                except self.package.PackagingError:
                    refused = True
                except FileNotFoundError:
                    pass  # Preserve an explicit assertion RED, not an IO harness error.
                finally:
                    self.write(original, contents)
                self.assertFalse(os.path.lexists(destination), "invalid_input_created_output")
                self.assertTrue(refused, "missing_input_was_not_rejected_as_packaging_error")

    def assert_refused_without_output(self, **overrides):
        destination = overrides.get("output", self.output)
        with self.assertRaises(self.package.PackagingError):
            self.assemble(**overrides)
        self.assertFalse(os.path.lexists(destination), "refusal_created_output")

    def test_selected_symlink_leaves_are_rejected_without_following_them(self):
        originals = sorted(p for p in self.source.rglob("*") if p.is_file())
        originals.extend(self.weights / name for name in WEIGHTS)
        originals.append(self.binary)
        for index, original in enumerate(originals):
            with self.subTest(input=original.relative_to(self.root).as_posix()):
                saved = original.with_name(original.name + ".fixture-saved")
                original.rename(saved)
                original.symlink_to(saved)
                try:
                    self.assert_refused_without_output(output=self.root / ("linked-kit-" + str(index)))
                finally:
                    original.unlink()
                    saved.rename(original)

    def test_symlink_directory_components_and_roots_are_rejected(self):
        originals = [self.source, self.weights, self.source / "models/openani-1/openani",
                     self.source / "assets/characters/alice-chan"]
        for index, original in enumerate(originals):
            with self.subTest(component=original.relative_to(self.root).as_posix()):
                saved = original.with_name(original.name + ".fixture-saved")
                original.rename(saved)
                original.symlink_to(saved, target_is_directory=True)
                try:
                    self.assert_refused_without_output(output=self.root / ("linked-dir-kit-" + str(index)))
                finally:
                    original.unlink()
                    saved.rename(original)

    def test_nonregular_and_dangling_selected_inputs_are_rejected(self):
        original = self.weights / WEIGHTS[-1]
        original.unlink()
        for kind in ("directory", "fifo", "dangling-link"):
            with self.subTest(kind=kind):
                if kind == "directory":
                    original.mkdir()
                elif kind == "fifo":
                    os.mkfifo(original)
                else:
                    original.symlink_to(self.root / "nonexistent")
                try:
                    self.assert_refused_without_output()
                finally:
                    if kind == "directory":
                        original.rmdir()
                    else:
                        original.unlink()

    def test_existing_outputs_including_dangling_links_are_never_reused(self):
        target = self.root / "existing-output-link-target"
        target.mkdir()
        for kind in ("file", "directory", "symlink", "dangling-link"):
            with self.subTest(kind=kind):
                destination = self.root / ("existing-" + kind)
                if kind == "file":
                    destination.write_bytes(b"preserve fixture file")
                elif kind == "directory":
                    destination.mkdir()
                    (destination / "sentinel").write_bytes(b"preserve fixture directory")
                else:
                    destination.symlink_to(target if kind == "symlink" else self.root / "not-created")
                refused = False
                try:
                    self.assemble(output=destination)
                except self.package.PackagingError:
                    refused = True
                except FileExistsError:
                    pass
                self.assertTrue(refused, "existing_output_not_rejected_as_packaging_error")
                if kind == "file":
                    self.assertEqual(destination.read_bytes(), b"preserve fixture file")
                elif kind == "directory":
                    self.assertEqual(list(destination.iterdir()), [destination / "sentinel"])
                else:
                    self.assertTrue(destination.is_symlink())
                self.assertEqual(list(target.iterdir()), [])

    def test_output_parent_symlinks_are_rejected_before_copying(self):
        target = self.root / "actual output parent"
        target.mkdir()
        alias = self.root / "symlink output parent"
        alias.symlink_to(target, target_is_directory=True)
        self.assert_refused_without_output(output=alias / "kit")
        self.assertEqual(list(target.iterdir()), [])

    def test_non_arm64_or_non_executable_macho_is_rejected_before_output(self):
        cases = {
            "text": b"not a Mach-O executable\n",
            "truncated": b"\xcf\xfa\xed\xfe",
            "x86_64": struct.pack("<8I", 0xFEEDFACF, 0x01000007, 3, 2, 0, 0, 0, 0),
            "dylib": struct.pack("<8I", 0xFEEDFACF, 0x0100000C, 0, 6, 0, 0, 0, 0),
            "fat": struct.pack(">2I", 0xCAFEBABE, 2) + b"\0" * 32,
            "missing-load-commands": struct.pack("<8I", 0xFEEDFACF, 0x0100000C, 0, 2, 1, 16, 0, 0),
        }
        for name, contents in cases.items():
            with self.subTest(format=name):
                self.binary.write_bytes(contents)
                self.assert_refused_without_output(output=self.root / ("invalid-binary-" + name))

    def test_signed_build_requires_macos_arm64_before_output_creation(self):
        for system, machine in (("Linux", "arm64"), ("Darwin", "x86_64"), ("Windows", "ARM64")):
            with self.subTest(system=system, machine=machine):
                with mock.patch("platform.system", return_value=system), mock.patch("platform.machine", return_value=machine):
                    self.assert_refused_without_output(no_sign=False,
                        output=self.root / ("wrong-host-" + system + machine))

    def test_signing_targets_only_owned_copies_before_final_manifest(self):
        calls = []
        owned_binary = self.output / EXECUTABLES / "openanimates-desktop"
        owned_app = self.output / APP
        original = self.binary.read_bytes()
        original_mode = self.binary.stat().st_mode

        def codesign_boundary(command, **options):
            calls.append(command)
            self.assertTrue(options.get("check"))
            self.assertFalse(options.get("shell", False))
            self.assertFalse((self.output / "manifest.json").exists())
            if command[-1] == str(owned_binary):
                self.assertEqual(owned_binary.read_bytes(), original)
                self.assertNotEqual(owned_binary.stat().st_ino, self.binary.stat().st_ino)
                owned_binary.write_bytes(original + b"SYNTHETIC SIGNATURE FIXTURE")
            elif "--verify" not in command:
                self.write(owned_app / "Contents/_CodeSignature/CodeResources", b"SYNTHETIC SEAL FIXTURE")
            return subprocess.CompletedProcess(command, 0, stdout="", stderr="")

        with mock.patch("platform.system", return_value="Darwin"), mock.patch("platform.machine", return_value="arm64"):
            with mock.patch("subprocess.run", side_effect=codesign_boundary):
                self.assemble(no_sign=False)
        self.assertEqual(calls, [
            ["/usr/bin/codesign", "--force", "--sign", "-", str(owned_binary)],
            ["/usr/bin/codesign", "--force", "--sign", "-", str(owned_app)],
            ["/usr/bin/codesign", "--verify", "--deep", "--strict", str(owned_app)],
        ])
        self.assertEqual(self.binary.read_bytes(), original)
        self.assertEqual(self.binary.stat().st_mode, original_mode)
        manifest = json.loads((self.output / "manifest.json").read_text("utf-8"))
        self.assertEqual(manifest["signing"], "ad-hoc")
        records = {record["path"]: record for record in manifest["files"]}
        signed = records[(EXECUTABLES / "openanimates-desktop").as_posix()]
        self.assertEqual(signed["sha256"], hashlib.sha256(owned_binary.read_bytes()).hexdigest())
        self.assertIn((APP / "Contents/_CodeSignature/CodeResources").as_posix(), records)

    def test_codesign_failure_never_commits_a_success_manifest(self):
        original = self.binary.read_bytes()
        for stage in range(3):
            with self.subTest(stage=stage):
                destination = self.root / ("codesign-failed-" + str(stage))
                calls = []

                def failing_codesign(command, **_options):
                    calls.append(command)
                    if len(calls) == stage + 1:
                        raise subprocess.CalledProcessError(1, command, stderr="SYNTHETIC codesign refusal")
                    return subprocess.CompletedProcess(command, 0, stdout="", stderr="")

                refused = False
                with mock.patch("platform.system", return_value="Darwin"), mock.patch("platform.machine", return_value="arm64"):
                    with mock.patch("subprocess.run", side_effect=failing_codesign):
                        try:
                            self.assemble(no_sign=False, output=destination)
                        except self.package.PackagingError:
                            refused = True
                        except subprocess.CalledProcessError:
                            pass
                self.assertTrue(refused, "codesign_failure_was_not_a_packaging_error")
                self.assertEqual(len(calls), stage + 1)
                self.assertFalse((destination / "manifest.json").exists())
                self.assertEqual(self.binary.read_bytes(), original)

    def test_no_sign_fixture_mode_never_invokes_an_external_command(self):
        with mock.patch("subprocess.run", side_effect=AssertionError("no_sign_invoked_command")):
            self.assemble()
        self.assert_payload(self.output)

    def cli(self, *arguments, script=PACKAGE_PATH):
        return subprocess.run([sys.executable, "-I", "-B", str(script), *map(str, arguments)],
                              cwd=self.root, stdin=subprocess.DEVNULL, capture_output=True,
                              text=True, timeout=30)

    def test_cli_assembles_fixture_and_refuses_a_second_run(self):
        arguments = ("--source", self.source, "--binary", self.binary,
                     "--weights", self.weights, "--output", self.output, "--no-sign")
        result = self.cli(*arguments)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertTrue(self.output.is_dir(), "CLI_did_not_assemble_fixture")
        self.assertIn("DO NOT PUBLISH", result.stderr)
        self.assert_payload(self.output)
        before = (self.output / "manifest.json").read_bytes()
        repeated = self.cli(*arguments)
        self.assertEqual(repeated.returncode, 1, repeated.stderr)
        self.assertIn("already exists", repeated.stderr)
        self.assertNotIn("Traceback", repeated.stderr)
        self.assertEqual((self.output / "manifest.json").read_bytes(), before)

    def test_cli_default_source_is_its_repository_not_current_directory(self):
        # Only the owned helper is copied, never an upstream project script.
        fixture_script = self.source / "macos/package.py"
        fixture_script.write_bytes(PACKAGE_PATH.read_bytes())
        result = self.cli("--binary", self.binary, "--weights", self.weights,
                          "--output", self.output, "--no-sign", script=fixture_script)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertTrue(self.output.is_dir(), "CLI_default_source_did_not_assemble_fixture")
        self.assert_payload(self.output)

    def test_cli_requires_explicit_binary_weights_and_output(self):
        for missing in ("binary", "weights", "output"):
            with self.subTest(missing=missing):
                values = {"binary": self.binary, "weights": self.weights, "output": self.output}
                values.pop(missing)
                arguments = ["--source", self.source, "--no-sign"]
                for name, value in values.items():
                    arguments.extend(("--" + name, value))
                result = self.cli(*arguments)
                self.assertEqual(result.returncode, 2, result.stderr)
                self.assertFalse(os.path.lexists(self.output))

    def test_synthetic_fixture_assembly_has_exact_payload_plist_manifest(self):
        try:
            self.assemble()
        except self.package.PackagingError:
            self.fail("valid_synthetic_fixture_was_rejected")
        self.assert_payload(self.output)
        other = self.root / "another kit"
        self.assemble(output=other)
        self.assertEqual((self.output / "manifest.json").read_bytes(),
                         (other / "manifest.json").read_bytes())


if __name__ == "__main__":
    unittest.main()
