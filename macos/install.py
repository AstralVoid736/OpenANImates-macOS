#!/usr/bin/env python3
"""Install the Apple Silicon preview without touching global Python."""
import argparse
import os
import plistlib
import runpy
import shutil
import stat
import subprocess
from pathlib import Path
import sys


class InstallError(Exception):
    """An actionable installation refusal."""


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--app', type=Path, default=Path(__file__).absolute().parent / 'OpenANImates macOS.app')
    parser.add_argument('--destination', type=Path, default=Path.home() / 'Applications' / 'OpenANImates macOS.app')
    parser.add_argument('--data-dir', type=Path, default=Path.home() / 'Library' / 'Application Support' / 'OpenANImates-macOS')
    python = parser.add_mutually_exclusive_group()
    python.add_argument('--python', type=Path)
    python.add_argument('--reuse-python', type=Path)
    parser.add_argument('--allow-downloads', action='store_true')
    args = parser.parse_args(argv)
    try:
        if args.destination.exists() or args.destination.is_symlink():
            raise InstallError('destination already exists; choose a different --destination. No changes made.')
        if not args.reuse_python and not args.allow_downloads:
            raise InstallError('No changes made. PyPI downloads require explicit --allow-downloads; offline use requires --reuse-python PATH.')
        app = args.app.expanduser().absolute()
        destination = args.destination.expanduser().absolute()
        data = args.data_dir.expanduser().absolute()
        validate_app(app)
        refuse_symlink_path(data)
        if (data / 'python-path').exists() or (data / 'python-path').is_symlink():
            raise InstallError('Existing python-path configuration will not be overwritten. Choose another --data-dir.')
        runtime = runpy.run_path(str(app / 'Contents' / 'Resources' / 'launch.py'))
        pins = read_lock(app / 'Contents' / 'Resources' / 'requirements.lock.txt')
        try:
            runtime['guard_data'](data, app)
            runtime['guard_data'](data, destination)
        except runtime['RuntimeError'] as exc:
            raise InstallError(str(exc)) from exc
        if destination in app.parents or app in destination.parents:
            raise InstallError('Destination must be outside and separate from the source app.')
        data.mkdir(parents=True, mode=0o700, exist_ok=True)
        env = runtime['private_environment'](data, os.environ)
        for name in ['home', 'tmp', 'cache', 'config', 'state', 'logs']:
            (data / name).mkdir(mode=0o700, exist_ok=True)
        try:
            if args.reuse_python:
                selected = runtime['validate_python'](args.reuse_python, pins, env, data)
            else:
                base = args.python or discover_python()
                base = runtime['validate_python'](base, pins, env, data, dependencies=False)
                venv = data / 'venv'
                if venv.exists() or venv.is_symlink():
                    raise InstallError('Existing venv will not be overwritten. Choose another --data-dir.')
                run_checked([str(base), '-I', '-B', '-m', 'venv', str(venv)], env, data)
                selected = venv / 'bin' / 'python3'
                run_checked([str(selected), '-I', '-B', '-m', 'pip', '--isolated',
                    '--disable-pip-version-check', '--no-input', 'install', '--only-binary=:all:',
                    '--index-url', 'https://pypi.org/simple', '--no-deps', '--no-cache-dir',
                    '--no-compile', '-r', str(app / 'Contents' / 'Resources' / 'requirements.lock.txt')], env, data)
                selected = runtime['validate_python'](selected, pins, env, data)
        except runtime['RuntimeError'] as exc:
            raise InstallError(str(exc)) from exc
        refuse_symlink_path(destination.parent)
        destination.parent.mkdir(parents=True, exist_ok=True)
        destination.mkdir(mode=0o755)  # Exclusive reservation: never overwrite another app.
        try:
            shutil.copytree(app, destination, dirs_exist_ok=True, symlinks=True)
            validate_app(destination)
            with (data / 'python-path').open('x', encoding='utf-8') as pointer:
                os.chmod(pointer.fileno(), 0o600)
                pointer.write(str(selected) + '\n')
        except BaseException:
            shutil.rmtree(destination)
            raise
        print('Installed: ' + str(destination))
        print('Private data: ' + str(data))
        return 0
    except (InstallError, OSError, ValueError) as exc:
        print('OpenANImates installer: ' + str(exc), file=sys.stderr)
        return 1


def discover_python():
    found = shutil.which('python3.12')
    if found:
        return Path(found)
    for path in ['/Library/Frameworks/Python.framework/Versions/3.12/bin/python3.12',
                 '/opt/homebrew/bin/python3.12', '/usr/local/bin/python3.12']:
        if Path(path).is_file():
            return Path(path)
    raise InstallError('Python 3.12 not found. Install native macOS arm64 Python 3.12 from python.org, then rerun with --python /absolute/path/to/python3.12. This installer never installs Python, Homebrew or Rust and never uses sudo.')


def run_checked(command, env, data):
    with (data / 'logs' / 'install.log').open('a', encoding='utf-8') as log:
        try:
            result = subprocess.run(command, env=env, cwd=data, stdout=log,
                                    stderr=subprocess.STDOUT, timeout=1800)
        except (OSError, subprocess.TimeoutExpired) as exc:
            raise InstallError('Python setup failed; see private logs/install.log. No app was committed.') from exc
        if result.returncode != 0:
            raise InstallError('Python setup failed; see private logs/install.log. No app was committed.')


def refuse_symlink_path(path):
    for component in [path, *path.parents]:
        if component.is_symlink():
            raise InstallError('Symlink paths are not supported: ' + str(component))


def validate_app(app):
    refuse_symlink_path(app)
    if not app.is_dir() or app.suffix != '.app':
        raise InstallError('Expected the adjacent OpenANImates macOS.app; use --app PATH.')
    for base, directories, files in os.walk(app, followlinks=False):
        for name in directories + files:
            path = Path(base) / name
            if path.is_symlink() or not (stat.S_ISDIR(path.lstat().st_mode) or stat.S_ISREG(path.lstat().st_mode)):
                raise InstallError('Symlink or special file in app source: ' + str(path))
    info = plistlib.loads((app / 'Contents' / 'Info.plist').read_bytes())
    if info.get('CFBundleIdentifier') != 'io.github.astralvoid736.openanimates.macos' or info.get('CFBundleExecutable') != 'OpenANImates':
        raise InstallError('Unexpected application identity.')
    for name in ['Contents/MacOS/OpenANImates', 'Contents/MacOS/openanimates-desktop',
                 'Contents/Resources/launch.py', 'Contents/Resources/requirements.lock.txt',
                 'Contents/Resources/assets/characters/alice-chan/Alice.Chan.Uniform.ver.1.0.2.vrm',
                 'Contents/Resources/models/openani-1/openani_producer.py',
                 'Contents/Resources/models/openani-1/openani-1-body.safetensors',
                 'Contents/Resources/models/openani-1/openani-1-face.safetensors']:
        if not (app / name).is_file():
            raise InstallError('App resource missing: ' + name)
    if not (app / 'Contents' / 'Resources' / 'models' / 'openani-1' / 'gesture-clips').is_dir():
        raise InstallError('Bundled gesture clips are missing.')


def read_lock(path):
    pins = {}
    for line in path.read_text(encoding='utf-8').splitlines():
        if line.strip() and not line.startswith('#'):
            name, version = line.strip().split('==')
            if name in pins or not name or not version:
                raise ValueError('Invalid dependency lock')
            pins[name] = version
    if len(pins) != 13:
        raise ValueError('Expected exactly 13 pinned dependencies')
    return pins


if __name__ == '__main__':
    sys.exit(main())
