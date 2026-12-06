#!/usr/bin/env python3
"""Assemble the macOS preview kit using only the Python standard library.

The payload inventory is pinned to UPSTREAM_COMMIT, not a recursive source copy.
No project code is executed. No dependencies are installed or archives created.
"""
import argparse
from contextlib import ExitStack, contextmanager
import hashlib
import json
import os
from pathlib import Path
import platform
import plistlib
import shutil
import stat
import struct
import subprocess
import sys

VERSION = "0.0.1-macos-preview.1"
UPSTREAM_COMMIT = "3d9475d40e8dac9f574f5fe17c898b5f8a362b4c"
APP_NAME = "OpenANImates macOS.app"
RESOURCES = Path(APP_NAME) / "Contents/Resources"
EXECUTABLES = Path(APP_NAME) / "Contents/MacOS"
# Deliberately fixed names: globs could admit unreviewed/untracked Python code.
OPENANI_MODULES = (
    "__init__.py", "checkpoint.py", "data.py", "features.py", "garment.py",
    "generate.py", "gestures.py", "live.py", "model.py",
)
GESTURES = (
    "heart-cheek", "heart-send", "heart", "hem", "wave-both", "wave-high",
    "wave-left", "wave",
)
ALICE_FILES = (
    "Alice.Chan.Uniform.ver.1.0.2.vrm", "LICENSE.md", "UPSTREAM-README.md", "ADAPTATION.md",
)
MODEL_FILES = ("LICENSE", "NOTICE", "README.md", "openani_producer.py", "rig.py", "rig-track.npz")
WEIGHT_FILES = ("openani-1-body.safetensors", "openani-1-face.safetensors")


class PackagingError(Exception):
    """The kit cannot be assembled safely."""


def copy_plan(source, binary, weights):
    """Return the complete, explicit (input, kit-relative output, mode) list."""
    plan = [
        (source / "macos/OpenANImates", EXECUTABLES / "OpenANImates", 0o755),
        (binary, EXECUTABLES / "openanimates-desktop", 0o755),
        (source / "macos/launch.py", RESOURCES / "launch.py", 0o644),
    ]
    for name in ("install.py", "Install.command", "requirements.lock.txt",
                 "README-INSTALL.md", "RELEASE-NOTES.md"):
        plan.append((source / "macos" / name, Path(name), 0o755 if name == "Install.command" else 0o644))
    plan.append((source / "macos/requirements.lock.txt", RESOURCES / "requirements.lock.txt", 0o644))
    for name in ("LICENSE", "THIRD_PARTY_LICENSES.txt"):
        plan.extend(((source / name, Path(name), 0o644), (source / name, RESOURCES / name, 0o644)))
    relatives = [Path("assets/characters/alice-chan") / name for name in ALICE_FILES]
    relatives.extend(Path("models/openani-1") / name for name in MODEL_FILES)
    relatives.extend(Path("models/openani-1/openani") / name for name in OPENANI_MODULES)
    relatives.extend(Path("models/openani-1/gesture-clips") / name / "motion.npz" for name in GESTURES)
    plan.extend((source / relative, RESOURCES / relative, 0o644) for relative in relatives)
    plan.extend((weights / name, RESOURCES / "models/openani-1" / name, 0o644) for name in WEIGHT_FILES)
    return plan


def write_plist(output):
    """Write stable public bundle metadata, with no machine-specific fields."""
    metadata = {
        "CFBundleIdentifier": "io.github.astralvoid736.openanimates.macos",
        "CFBundleExecutable": "OpenANImates",
        "CFBundleName": "OpenANImates macOS",
        "CFBundlePackageType": "APPL",
        "CFBundleShortVersionString": "0.0.1",
        "CFBundleVersion": "1",
        "LSMinimumSystemVersion": "15.0",
        "NSHighResolutionCapable": True,
        "NSMicrophoneUsageDescription": (
            "OpenANImates uses the microphone only when you explicitly start microphone input."
        ),
    }
    path = output / APP_NAME / "Contents/Info.plist"
    path.write_bytes(plistlib.dumps(metadata, sort_keys=True))
    path.chmod(0o644)


def write_manifest(output, no_sign):
    """Hash the final payload, excluding the manifest itself, in sorted order."""
    records = []
    for path in sorted(output.rglob("*"), key=lambda item: item.relative_to(output).as_posix()):
        if path.is_file() and path.name != "manifest.json":
            digest = hashlib.sha256()
            with path.open("rb") as handle:
                for block in iter(lambda: handle.read(1024 * 1024), b""):
                    digest.update(block)
            records.append({
                "path": path.relative_to(output).as_posix(),
                "mode": format(stat.S_IMODE(path.stat().st_mode), "04o"),
                "size": path.stat().st_size,
                "sha256": digest.hexdigest(),
            })
    manifest = {
        "format": 1,
        "version": VERSION,
        "upstream_commit": UPSTREAM_COMMIT,
        "signing": "unsigned-test-only" if no_sign else "ad-hoc",
        "files": records,
    }
    path = output / "manifest.json"
    path.write_text(json.dumps(manifest, ensure_ascii=False, indent=2, sort_keys=True) + "\n", encoding="utf-8")
    path.chmod(0o644)


def open_nofollow(path, *, directory=False):
    """Open a pinned descriptor without following any path-component links."""
    path = path.absolute()  # Do not resolve(): that would conceal source symlinks.
    directory_flags = os.O_RDONLY | os.O_DIRECTORY | os.O_NOFOLLOW
    parent = os.open(path.anchor, directory_flags)
    try:
        for component in path.parts[1:-1]:
            child = os.open(component, directory_flags, dir_fd=parent)
            os.close(parent)
            parent = child
        flags = directory_flags if directory else os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK
        descriptor = os.open(path.name or path.anchor, flags, dir_fd=parent)
        if not directory and not stat.S_ISREG(os.fstat(descriptor).st_mode):
            os.close(descriptor)
            raise PackagingError("Nonregular required input: " + str(path))
        return descriptor
    except OSError as error:
        raise PackagingError("Missing, unreadable or symlinked path: " + str(path)) from error
    finally:
        os.close(parent)


@contextmanager
def open_input(path):
    """Hold a validated regular input open throughout assembly."""
    with os.fdopen(open_nofollow(path), "rb") as handle:
        yield handle


def validate_binary(handle):
    """Require a thin, little-endian 64-bit arm64 Mach-O executable header.

    This is an architecture/type check, not proof of Rust provenance or launch
    compatibility. The real build still needs codesign verification and smoke QA.
    """
    handle.seek(0)
    header = handle.read(32)
    if len(header) != 32:
        raise PackagingError("--binary must be a thin arm64 Mach-O executable")
    magic, cpu, _subtype, kind, commands, command_bytes, _flags, _reserved = struct.unpack("<8I", header)
    if (magic, cpu, kind) != (0xFEEDFACF, 0x0100000C, 2):
        raise PackagingError("--binary must be a thin arm64 Mach-O executable")
    if command_bytes > os.fstat(handle.fileno()).st_size - 32 or commands * 8 > command_bytes:
        raise PackagingError("Mach-O load-command region is truncated or invalid")
    handle.seek(0)


def sign_app(output):
    """Ad-hoc sign only owned copies, then verify the complete bundle."""
    binary = output / EXECUTABLES / "openanimates-desktop"
    app = output / APP_NAME
    commands = (
        ["/usr/bin/codesign", "--force", "--sign", "-", str(binary)],
        ["/usr/bin/codesign", "--force", "--sign", "-", str(app)],
        ["/usr/bin/codesign", "--verify", "--deep", "--strict", str(app)],
    )
    for command in commands:
        try:
            subprocess.run(command, check=True, stdin=subprocess.DEVNULL,
                           stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True, timeout=120)
        except subprocess.CalledProcessError as error:
            raise PackagingError("codesign failed; incomplete output has no success manifest") from error


def assemble(*, source, binary, weights, output, no_sign=False):
    """Build a new kit, never modifying the inputs."""
    source, binary, weights, output = (Path(value).absolute() for value in (source, binary, weights, output))
    if os.path.lexists(output):
        raise PackagingError("Output already exists (including symlinks): " + str(output))
    if not no_sign and (platform.system(), platform.machine()) != ("Darwin", "arm64"):
        raise PackagingError("Real packaging requires macOS arm64; --no-sign is for synthetic fixtures only")
    plan = copy_plan(source, binary, weights)
    with ExitStack() as stack:
        parent = open_nofollow(output.parent, directory=True)
        stack.callback(os.close, parent)
        inputs = {}
        for original, _, _ in plan:
            if original not in inputs:
                inputs[original] = stack.enter_context(open_input(original))
        validate_binary(inputs[binary])
        try:
            os.mkdir(output.name, 0o755, dir_fd=parent)
        except FileExistsError as error:
            raise PackagingError("Output appeared during preflight: " + str(output)) from error
        for original, relative, mode in plan:
            destination = output / relative
            destination.parent.mkdir(parents=True, exist_ok=True)
            inputs[original].seek(0)
            with destination.open("xb") as handle:
                shutil.copyfileobj(inputs[original], handle)
            destination.chmod(mode)
        write_plist(output)
        if not no_sign:
            sign_app(output)
        write_manifest(output, no_sign)
    return output


def main(argv=None):
    """CLI: signed assembly by default; unsigned output is test-only."""
    parser = argparse.ArgumentParser(description=__doc__, epilog=(
        "README-INSTALL.md and RELEASE-NOTES.md are required in source/macos. "
        "Output's parent must already exist. Review the kit before archiving; "
        "ad-hoc signing is not notarization."
    ))
    parser.add_argument("--binary", type=Path, required=True, help="exact rebuilt Rust arm64 Mach-O executable")
    parser.add_argument("--weights", type=Path, required=True, help="directory containing both openani-1 safetensors weights")
    parser.add_argument("--output", type=Path, required=True, help="NONEXISTENT kit root (including no dangling symlink)")
    parser.add_argument("--source", type=Path, default=Path(__file__).absolute().parents[1],
                        help="source repository root (default: parent of this script's macos directory)")
    parser.add_argument("--no-sign", action="store_true", default=False,
                        help="synthetic fixture tests ONLY; DO NOT PUBLISH unsigned output")
    args = parser.parse_args(argv)
    if args.no_sign:
        print("WARNING: --no-sign is for synthetic fixtures only. DO NOT PUBLISH this kit.", file=sys.stderr)
    try:
        assemble(source=args.source, binary=args.binary, weights=args.weights,
                 output=args.output, no_sign=args.no_sign)
    except (PackagingError, OSError, subprocess.SubprocessError) as error:
        print("Packaging refused: " + str(error), file=sys.stderr)
        return 1
    print("Assembled " + VERSION + "; payload manifest: " + str(args.output / "manifest.json"))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
