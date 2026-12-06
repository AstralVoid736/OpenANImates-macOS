#!/usr/bin/env python3
"""Private-data, offline launcher for OpenANImates macOS preview."""
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile


PROBE = r'''
import importlib, importlib.metadata, json, platform, sys
pins = json.loads(sys.argv[1])
check = sys.argv[2] == '1'
report = dict(system=platform.system(), machine=platform.machine(),
              version=list(sys.version_info[:2]), versions={}, import_errors=[])
if check:
    for name in pins:
        try:
            report['versions'][name] = importlib.metadata.version(name)
        except importlib.metadata.PackageNotFoundError:
            report['versions'][name] = None
    if report['versions'] == pins:
        for name in ['setuptools'] + [n for n in pins if n != 'setuptools']:
            try:
                importlib.import_module(name.replace('-', '_'))
            except Exception:
                report['import_errors'].append(name)
print(json.dumps(report))
'''


class RuntimeError(Exception):
    """An actionable, non-secret runtime diagnostic."""


def validate_python(python, pins, env, cwd, dependencies=True):
    python = Path(python).expanduser().absolute()
    if not python.is_file():
        raise RuntimeError('Python 3.12 is missing. Install native macOS arm64 Python 3.12 from python.org, then rerun Install.command with --python PATH; no sudo or Homebrew is required by this installer.')
    try:
        result = subprocess.run([str(python), '-I', '-B', '-c', PROBE,
                                 json.dumps(pins), '1' if dependencies else '0'],
                                cwd=cwd, env=env, capture_output=True, text=True, timeout=120)
        if result.returncode != 0:
            raise RuntimeError('Python validation failed. A working native macOS arm64 Python 3.12 is required.')
        report = json.loads(result.stdout)
    except (OSError, ValueError, subprocess.TimeoutExpired) as exc:
        raise RuntimeError('Cannot validate Python 3.12; rerun the installer with --python PATH.') from exc
    if (report.get('system'), report.get('machine'), report.get('version')) != ('Darwin', 'arm64', [3, 12]):
        raise RuntimeError('Native macOS arm64 Python 3.12 is required (not Rosetta). Use --python PATH.')
    if dependencies and (report.get('versions') != pins or report.get('import_errors') != []):
        raise RuntimeError('Python dependencies do not match requirements.lock.txt or cannot import. Rerun installer with a matching --reuse-python PATH, or explicitly consent to --allow-downloads.')
    return python


def guard_data(data, app):
    if data == app or data in app.parents or app in data.parents:
        raise RuntimeError('Private data must be outside and separate from the app bundle.')
    for component in [data, *data.parents]:
        if component.is_symlink():
            raise RuntimeError('Symlink data paths are not supported.')
    # Check every mutable target before creating anything; never follow a pre-existing link.
    for name in ['home', 'tmp', 'cache', 'config', 'state', 'logs', 'run',
                 'python-path', 'venv', 'logs/desktop.log', 'logs/install.log']:
        path = data / name
        if path.is_symlink():
            raise RuntimeError('Symlink mutable data targets are not supported.')


def private_environment(data, ambient):
    keep = ('LANG', 'LC_ALL', 'LC_CTYPE', 'LC_MESSAGES', 'USER', 'LOGNAME',
            'SECURITYSESSIONID', 'XPC_SERVICE_NAME', '__CF_USER_TEXT_ENCODING')
    env = {key: ambient[key] for key in keep if key in ambient}
    env.update(PATH='/usr/bin:/bin:/usr/sbin:/sbin', HOME=str(data / 'home'),
               TMPDIR=str(data / 'tmp') + '/', TMP=str(data / 'tmp'), TEMP=str(data / 'tmp'),
               XDG_CACHE_HOME=str(data / 'cache'), XDG_CONFIG_HOME=str(data / 'config'),
               XDG_DATA_HOME=str(data / 'state'), HF_HOME=str(data / 'cache' / 'huggingface'),
               TORCH_HOME=str(data / 'cache' / 'torch'), HF_HUB_OFFLINE='1',
               TRANSFORMERS_OFFLINE='1', OPENANI_HF_REPO='',
               OMP_NUM_THREADS='2', MKL_NUM_THREADS='2', VECLIB_MAXIMUM_THREADS='2')
    return env


def new_profile(resources, python):
    alice = str(resources / 'assets' / 'characters' / 'alice-chan' / 'Alice.Chan.Uniform.ver.1.0.2.vrm')
    producer = str(resources / 'models' / 'openani-1' / 'openani_producer.py')
    return {
        'asset': alice, 'manual_asset': alice, 'manual_override': True,
        'characters': [alice], 'wardrobe': 'neutral',
        'cloth_physics': True, 'physics': {'enabled': True, 'mode': 'engine'},
        'lighting': {'wall_shadow': False},
        'openani_auto_start': True,
        'openani': {'program': str(python), 'args': [
            '-I', '-B', producer, '--device', 'cpu', '--seed', '42', '--avatar', alice]},
        'model': '', 'harness': 'http', 'endpoint': '', 'executable': '',
        'streaming': False, 'global_ptt': False, 'alt_chat': False,
        'dsh': {'program': '', 'args': [], 'runtime': 'auto', 'custom': True,
                'provider': '', 'base_url': '', 'api_key': ''},
        'speech': {'stt_url': '', 'tts_url': ''},
    }


def main():
    os.umask(0o077)
    resources = Path(__file__).absolute().parent
    app = resources.parent.parent
    raw_data = os.environ.get('OPENANIMATES_MACOS_DATA_DIR')
    data = Path(raw_data).expanduser().absolute() if raw_data else Path.home() / 'Library' / 'Application Support' / 'OpenANImates-macOS'
    try:
        guard_data(data, app)
        data.mkdir(parents=True, mode=0o700, exist_ok=True)
        for name in ['home', 'tmp', 'cache', 'config', 'state', 'logs', 'run']:
            (data / name).mkdir(mode=0o700, exist_ok=True)
        env = private_environment(data, os.environ)
        pointer = (data / 'python-path').read_text(encoding='utf-8').strip()
        pins = dict(line.split('==') for line in (resources / 'requirements.lock.txt').read_text(encoding='utf-8').splitlines() if line.strip() and not line.startswith('#'))
        python = validate_python(pointer, pins, env, data)
        # A fresh per-launch profile never imports or overwrites the user's profile.json.
        # Absolute bundle paths are rebuilt after relocation; only this private run file is mutable.
        fd, profile_name = tempfile.mkstemp(prefix='profile-', suffix='.json', dir=data / 'run')
        with os.fdopen(fd, 'w', encoding='utf-8') as profile:
            json.dump(new_profile(resources, python), profile, ensure_ascii=False, indent=2)
            profile.write('\n')
        desktop = app / 'Contents' / 'MacOS' / 'openanimates-desktop'
        log = os.open(data / 'logs' / 'desktop.log', os.O_WRONLY | os.O_CREAT | os.O_APPEND, 0o600)
        os.dup2(log, 1)
        os.dup2(log, 2)
        os.close(log)
        os.chdir(data)
        env['OPENANIMATES_PROFILE'] = profile_name
        os.execve(str(desktop), [str(desktop)], env)
    except (RuntimeError, OSError, ValueError) as exc:
        print('OpenANImates macOS: ' + str(exc), file=sys.stderr)
        return 1


if __name__ == '__main__':
    sys.exit(main())
