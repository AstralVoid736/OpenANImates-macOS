"""Offline stdlib fixtures; never inspect a user's runtime or install packages."""
import importlib.util
import json
import os
import plistlib
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path
import unittest

SOURCE = Path(__file__).resolve().parents[1]


def load_module(name):
    path = SOURCE / 'macos' / (name + '.py')
    spec = importlib.util.spec_from_file_location('macos_' + name, path)
    assert spec is not None and spec.loader is not None
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


class RuntimeTests(unittest.TestCase):
    def setUp(self):
        root = SOURCE.parent / 'evidence' / 'installer-fixtures'
        root.mkdir(parents=True, exist_ok=True)
        self.fixture = tempfile.TemporaryDirectory(prefix='case-', dir=root)
        self.addCleanup(self.fixture.cleanup)
        self.root = Path(self.fixture.name)
        self.data = self.root / 'данные data'
        self.destination = self.root / 'Applications' / 'OpenANImates macOS.app'
        self.app = self.root / 'preview с пробелами.app'
        resources = self.app / 'Contents' / 'Resources'
        resources.mkdir(parents=True)
        shutil.copyfile(SOURCE / 'macos' / 'requirements.lock.txt', resources / 'requirements.lock.txt')
        self.env = {'HOME': str(self.root), 'PATH': '/usr/bin:/bin',
                    'TMPDIR': str(self.root)}

    def cli(self, *args):
        return subprocess.run([sys.executable, '-I', '-B',
                               str(SOURCE / 'macos' / 'install.py'),
                               '--app', str(self.app), '--destination', str(self.destination),
                               '--data-dir', str(self.data), *map(str, args)],
                              capture_output=True, text=True, env=self.env, timeout=15)

    def test_without_consent_refuses_before_mutation(self):
        result = self.cli()
        self.assertNotEqual(result.returncode, 0)
        self.assertIn('--allow-downloads', result.stderr)
        self.assertFalse(self.data.exists())
        self.assertFalse(self.destination.parent.exists())

    def test_existing_destination_refused_unchanged_before_any_work(self):
        for kind in ('file', 'directory', 'dangling-link'):
            with self.subTest(kind=kind):
                self.destination.parent.mkdir(parents=True, exist_ok=True)
                if kind == 'file':
                    self.destination.write_bytes(b'owned app sentinel')
                elif kind == 'directory':
                    self.destination.mkdir()
                    (self.destination / 'sentinel').write_bytes(b'owned config')
                else:
                    self.destination.symlink_to(self.root / 'absent')
                result = self.cli('--allow-downloads', '--python', self.root / 'must-not-run')
                self.assertNotEqual(result.returncode, 0)
                self.assertIn('destination already exists', result.stderr)
                self.assertFalse(self.data.exists())
                if kind == 'file':
                    self.assertEqual(self.destination.read_bytes(), b'owned app sentinel')
                    self.destination.unlink()
                elif kind == 'directory':
                    self.assertEqual((self.destination / 'sentinel').read_bytes(), b'owned config')
                    shutil.rmtree(self.destination)
                else:
                    self.assertEqual(os.readlink(self.destination), str(self.root / 'absent'))
                    self.destination.unlink()

    def fake_python(self, **changes):
        """Explicit fake platform/dependency boundary, not a real package smoke."""
        pins = load_module('install').read_lock(SOURCE / 'macos' / 'requirements.lock.txt')
        reply = {'system': 'Darwin', 'machine': 'arm64', 'version': [3, 12],
                 'versions': pins, 'import_errors': []}
        reply.update(changes)
        response = self.root / 'probe.json'
        response.write_text(json.dumps(reply), encoding='utf-8')
        calls = self.root / 'python-calls.jsonl'
        executable = self.root / 'python 3.12 fixture'
        executable.write_text('#!/usr/bin/python3\nimport json,sys\n'
                              'from pathlib import Path\nimport shutil\n'
                              'with open(' + repr(str(calls)) + ', "a") as f: f.write(json.dumps(sys.argv[1:]) + "\\n")\n'
                              'if sys.argv[1:5] == ["-I", "-B", "-m", "venv"]:\n'
                              ' p = Path(sys.argv[5]) / "bin" / "python3"; p.parent.mkdir(parents=True); shutil.copyfile(__file__, p); p.chmod(0o700)\n'
                              'print(Path(' + repr(str(response)) + ').read_text())\n', encoding='utf-8')
        executable.chmod(0o700)
        return executable

    def test_native_lock_matching_python_is_accepted_offline(self):
        runtime = load_module('launch')
        python = self.fake_python()
        pins = load_module('install').read_lock(SOURCE / 'macos' / 'requirements.lock.txt')
        try:
            actual = runtime.validate_python(python, pins, self.env, self.root)
        except runtime.RuntimeError as exc:
            self.fail('valid native fixture rejected: ' + str(exc))
        self.assertEqual(actual, python.absolute())

    def complete_app(self):
        resources = self.app / 'Contents' / 'Resources'
        shutil.copyfile(SOURCE / 'macos' / 'launch.py', resources / 'launch.py')
        files = ['assets/characters/alice-chan/Alice.Chan.Uniform.ver.1.0.2.vrm',
                 'models/openani-1/openani_producer.py',
                 'models/openani-1/openani-1-body.safetensors',
                 'models/openani-1/openani-1-face.safetensors']
        for name in files:
            path = resources / name
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_bytes(b'public synthetic fixture, not real model')
        (resources / 'models/openani-1/gesture-clips').mkdir()
        binaries = self.app / 'Contents' / 'MacOS'
        binaries.mkdir()
        for name in ['OpenANImates', 'openanimates-desktop']:
            path = binaries / name
            path.write_text('#!/bin/sh\nexit 0\n', encoding='utf-8')
            path.chmod(0o755)
        (self.app / 'Contents' / 'Info.plist').write_bytes(plistlib.dumps({
            'CFBundleIdentifier': 'io.github.astralvoid736.openanimates.macos',
            'CFBundleShortVersionString': '0.0.1-macos-preview.1',
            'CFBundleExecutable': 'OpenANImates',
        }))

    def snapshot(self, root):
        return {str(p.relative_to(root)): (os.readlink(p) if p.is_symlink() else p.read_bytes())
                for p in root.rglob('*') if p.is_file() or p.is_symlink()}

    def test_offline_reuse_installs_copy_without_touching_python_or_profile(self):
        self.complete_app()
        python = self.fake_python()
        before_app = self.snapshot(self.app)
        before_python = python.read_bytes()
        self.data.mkdir()
        profile = self.data / 'profile.json'
        profile.write_bytes(b'{"synthetic_existing_profile":true}')
        result = self.cli('--reuse-python', python)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(self.snapshot(self.destination), before_app)
        self.assertEqual(self.snapshot(self.app), before_app)
        self.assertEqual(python.read_bytes(), before_python)
        self.assertEqual((self.data / 'python-path').read_text(), str(python.absolute()) + '\n')
        self.assertEqual(profile.read_bytes(), b'{"synthetic_existing_profile":true}')
        self.assertFalse((self.data / 'venv').exists())
        calls = [json.loads(s) for s in (self.root / 'python-calls.jsonl').read_text().splitlines()]
        self.assertTrue(all(c[:4] == ['-I', '-B', '-c', load_module('launch').PROBE] for c in calls))
        self.assertEqual(len(calls), 1)

    def test_relocated_runtime_uses_private_profile_and_allowlisted_environment(self):
        self.complete_app()
        python = self.fake_python()
        relocated = self.root / 'переезд app' / 'Alice preview.app'
        relocated.parent.mkdir()
        shutil.move(self.app, relocated)
        self.data.mkdir(mode=0o700)
        (self.data / 'python-path').write_text(str(python) + '\n')
        (self.data / 'profile.json').write_bytes(b'{"existing":"preserve-me"}')
        desktop = relocated / 'Contents' / 'MacOS' / 'openanimates-desktop'
        desktop.write_text('#!/usr/bin/python3\nimport json,os,sys\n'
                           'from pathlib import Path\n'
                           'Path("desktop-observed.json").write_text(json.dumps({"argv":sys.argv[1:],"env":dict(os.environ),"cwd":os.getcwd()}))\n'
                           'print("fixture stdout")\nprint("fixture stderr", file=sys.stderr)\n', encoding='utf-8')
        before = self.snapshot(relocated)
        env = dict(self.env, OPENANIMATES_MACOS_DATA_DIR=str(self.data),
                   AWS_SECRET_ACCESS_KEY='synthetic-cloud-sentinel',
                   PYTHONPATH='/synthetic/not-imported', HF_TOKEN='synthetic-token',
                   HTTPS_PROXY='http://synthetic.invalid', OPENAI_API_KEY='synthetic-key',
                   DYLD_LIBRARY_PATH='/synthetic', SSH_AUTH_SOCK='/synthetic',
                   LANG='ru_RU.UTF-8', XPC_SERVICE_NAME='fixture-session')
        result = subprocess.run([sys.executable, '-I', '-B',
                                 str(relocated / 'Contents' / 'Resources' / 'launch.py')],
                                cwd=self.root, env=env, capture_output=True, text=True, timeout=15)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertTrue((self.data / 'desktop-observed.json').is_file(), 'desktop was not executed')
        observed = json.loads((self.data / 'desktop-observed.json').read_text())
        self.assertEqual(observed['cwd'], str(self.data))
        # The real Rust consumer reads OPENANIMATES_PROFILE, not CLI flags.
        self.assertIn('OPENANIMATES_PROFILE', observed['env'])
        self.assertEqual(observed['argv'], [])
        profile_path = Path(observed['env']['OPENANIMATES_PROFILE'])
        self.assertTrue(profile_path.is_relative_to(self.data)) if hasattr(profile_path, 'is_relative_to') else self.assertIn(self.data, profile_path.parents)
        profile = json.loads(profile_path.read_text())
        resources = relocated / 'Contents' / 'Resources'
        alice = str(resources / 'assets/characters/alice-chan/Alice.Chan.Uniform.ver.1.0.2.vrm')
        self.assertEqual(profile['asset'], alice)
        self.assertEqual(profile['physics']['mode'], 'engine')
        self.assertTrue(profile['openani_auto_start'])
        self.assertFalse(profile['lighting']['wall_shadow'])
        self.assertEqual(profile['openani'], {'program': str(python), 'args': [
            '-I', '-B', str(resources / 'models/openani-1/openani_producer.py'),
            '--device', 'cpu', '--seed', '42', '--avatar', alice]})
        self.assertEqual(profile['model'], '')
        self.assertEqual(profile['endpoint'], '')
        self.assertEqual(profile['executable'], '')
        child = observed['env']
        for name in ['AWS_SECRET_ACCESS_KEY', 'PYTHONPATH', 'HF_TOKEN', 'HTTPS_PROXY',
                     'OPENAI_API_KEY', 'DYLD_LIBRARY_PATH', 'SSH_AUTH_SOCK']:
            self.assertNotIn(name, child)
        self.assertEqual(child['OPENANI_HF_REPO'], '')
        self.assertEqual(child['HF_HUB_OFFLINE'], '1')
        for name in ['OMP_NUM_THREADS', 'MKL_NUM_THREADS', 'VECLIB_MAXIMUM_THREADS']:
            self.assertEqual(child[name], '2')
        for name in ['HOME', 'TMPDIR', 'XDG_CACHE_HOME', 'HF_HOME']:
            self.assertIn(self.data, Path(child[name]).parents)
        self.assertEqual((self.data / 'profile.json').read_bytes(), b'{"existing":"preserve-me"}')
        self.assertEqual(self.snapshot(relocated), before)
        self.assertIn('fixture stdout', (self.data / 'logs' / 'desktop.log').read_text())
        self.assertIn('fixture stderr', (self.data / 'logs' / 'desktop.log').read_text())

    def test_shell_entrypoint_executes_python_isolated_without_eval_or_ambient_keys(self):
        self.complete_app()
        entry = self.app / 'Contents' / 'MacOS' / 'OpenANImates'
        shutil.copyfile(SOURCE / 'macos' / 'OpenANImates', entry)
        self.data.mkdir()
        receipt = self.root / 'shell-receipt.json'
        python = self.root / 'python ; literal $name'
        python.write_text('#!/usr/bin/python3\nimport json,os,sys\n'
                          'from pathlib import Path\nPath(' + repr(str(receipt)) + ').write_text(json.dumps({"argv":sys.argv[1:],"env":dict(os.environ)}))\n')
        python.chmod(0o700)
        (self.data / 'python-path').write_text(str(python) + '\n')
        env = dict(self.env, OPENANIMATES_MACOS_DATA_DIR=str(self.data),
                   OPENAI_API_KEY='synthetic-key', PYTHONPATH='/synthetic', HF_TOKEN='synthetic')
        result = subprocess.run(['/bin/sh', str(entry)], env=env, capture_output=True, text=True, timeout=15)
        self.assertEqual(result.returncode, 0, result.stderr)
        actual = json.loads(receipt.read_text())
        self.assertEqual(actual['argv'], ['-I', '-B', str(self.app / 'Contents' / 'Resources' / 'launch.py')])
        self.assertNotIn('OPENAI_API_KEY', actual['env'])
        self.assertNotIn('PYTHONPATH', actual['env'])
        self.assertNotIn('HF_TOKEN', actual['env'])
        self.assertEqual(actual['env']['OPENANIMATES_MACOS_DATA_DIR'], str(self.data))

    def test_explicit_download_mode_builds_private_venv_with_only_locked_binary_pypi_command(self):
        self.complete_app()
        python = self.fake_python()
        result = self.cli('--allow-downloads', '--python', python)
        self.assertEqual(result.returncode, 0, result.stderr)
        selected = self.data / 'venv' / 'bin' / 'python3'
        self.assertEqual((self.data / 'python-path').read_text(), str(selected) + '\n')
        calls = [json.loads(s) for s in (self.root / 'python-calls.jsonl').read_text().splitlines()]
        self.assertEqual(len(calls), 4)
        self.assertEqual(calls[0][:4], ['-I', '-B', '-c', load_module('launch').PROBE])
        self.assertEqual(calls[0][-1], '0')
        self.assertEqual(calls[1], ['-I', '-B', '-m', 'venv', str(self.data / 'venv')])
        self.assertEqual(calls[2], ['-I', '-B', '-m', 'pip', '--isolated',
            '--disable-pip-version-check', '--no-input', 'install', '--only-binary=:all:',
            '--index-url', 'https://pypi.org/simple', '--no-deps', '--no-cache-dir',
            '--no-compile', '-r', str(self.app / 'Contents' / 'Resources' / 'requirements.lock.txt')])
        self.assertEqual(calls[3][-1], '1')
        self.assertTrue(self.destination.is_dir())

    def test_install_command_requires_named_pypi_storage_consent(self):
        wrapper = SOURCE / 'macos' / 'Install.command'
        self.assertTrue(wrapper.is_file(), 'Install.command interface missing')
        kit = self.root / 'release kit'
        kit.mkdir()
        entry = kit / 'Install.command'
        shutil.copyfile(wrapper, entry)
        receipt = self.root / 'wrapper-argv.json'
        (kit / 'install.py').write_text('import json,sys\nfrom pathlib import Path\nPath(' + repr(str(receipt)) + ').write_text(json.dumps(sys.argv[1:]))\n')
        command = ['/bin/sh', str(entry), '--python', sys.executable,
                   '--destination', str(self.destination), '--data-dir', str(self.data)]
        refusal = subprocess.run(command, input='no\n', text=True, env=self.env,
                                 capture_output=True, timeout=15)
        self.assertNotEqual(refusal.returncode, 0)
        self.assertIn('https://pypi.org/simple', refusal.stdout)
        self.assertIn('storage', refusal.stdout.lower())
        self.assertFalse(receipt.exists())
        approval = subprocess.run(command, input='DOWNLOAD\n', text=True, env=self.env,
                                  capture_output=True, timeout=15)
        self.assertEqual(approval.returncode, 0, approval.stderr)
        self.assertIn('--allow-downloads', json.loads(receipt.read_text()))
        receipt.unlink()
        reuse = subprocess.run(['/bin/sh', str(entry), '--reuse-python', sys.executable],
                               input='', text=True, env=self.env, capture_output=True, timeout=15)
        self.assertEqual(reuse.returncode, 0, reuse.stderr)
        self.assertNotIn('--allow-downloads', json.loads(receipt.read_text()))

    def test_data_override_inside_signed_bundle_is_refused_without_writes(self):
        self.complete_app()
        python = self.fake_python()
        before = self.snapshot(self.app)
        forbidden = self.app / 'Contents' / 'Resources' / 'mutable-data'
        self.data = forbidden
        installed = self.cli('--reuse-python', python)
        self.assertNotEqual(installed.returncode, 0)
        self.assertIn('outside', installed.stderr)
        self.assertEqual(self.snapshot(self.app), before)
        env = dict(self.env, OPENANIMATES_MACOS_DATA_DIR=str(forbidden))
        launched = subprocess.run([sys.executable, '-I', '-B',
                                  str(self.app / 'Contents' / 'Resources' / 'launch.py')],
                                 env=env, capture_output=True, text=True, timeout=15)
        self.assertNotEqual(launched.returncode, 0)
        self.assertIn('outside', launched.stderr)
        self.assertEqual(self.snapshot(self.app), before)

    def test_existing_data_symlink_cannot_redirect_runtime_or_install_writes(self):
        self.complete_app()
        python = self.fake_python()
        self.data.mkdir()
        outside = self.root / 'owned outside target'
        outside.mkdir()
        (outside / 'sentinel').write_bytes(b'unchanged')
        (self.data / 'logs').symlink_to(outside, target_is_directory=True)
        before = self.snapshot(outside)
        installed = self.cli('--reuse-python', python)
        self.assertNotEqual(installed.returncode, 0)
        self.assertIn('Symlink', installed.stderr)
        self.assertFalse(self.destination.exists())
        self.assertFalse((self.data / 'python-path').exists())
        (self.data / 'python-path').write_text(str(python) + '\n')
        launched = subprocess.run([sys.executable, '-I', '-B',
                                  str(self.app / 'Contents' / 'Resources' / 'launch.py')],
                                 env=dict(self.env, OPENANIMATES_MACOS_DATA_DIR=str(self.data)),
                                 capture_output=True, text=True, timeout=15)
        self.assertNotEqual(launched.returncode, 0)
        self.assertIn('Symlink', launched.stderr)
        self.assertEqual(self.snapshot(outside), before)

    def test_exact_lock_matches_release_contract(self):
        installer = load_module('install')
        actual = installer.read_lock(SOURCE / 'macos' / 'requirements.lock.txt')
        self.assertEqual(actual, {
            'filelock': '4.3.3', 'fsspec': '2026.9.0', 'jinja2': '3.1.6',
            'markupsafe': '3.0.4', 'mpmath': '1.3.0', 'networkx': '3.7',
            'numpy': '2.5.5', 'safetensors': '0.8.0', 'scipy': '1.18.1',
            'setuptools': '81.0.0', 'sympy': '1.14.0', 'torch': '2.11.0',
            'typing-extensions': '4.16.0',
        })


if __name__ == '__main__':
    unittest.main()
