# OpenANImates macOS — Apple Silicon preview

[Русский](README.ru.md) · [Upstream project](https://github.com/howdeploy/OpenANImates) · [Releases](https://github.com/AstralVoid736/OpenANImates-macOS/releases)

A macOS-focused fork of OpenANImates, based on upstream commit `3d9475d40e8dac9f574f5fe17c898b5f8a362b4c`. This is a **non-notarized preview for Apple Silicon**, not an official upstream release or a universal Mac build.

## Download and install

Download **`OpenANImates-macOS-0.0.1-preview.1-arm64.zip`** and **`SHA256SUMS.txt`** from [the preview release](https://github.com/AstralVoid736/OpenANImates-macOS/releases/tag/v0.0.1-macos-preview.1). Do not choose GitHub's automatic “Source code” archive if you want the prebuilt desktop.

1. Requires an Apple Silicon Mac, macOS 15 or newer, and native **Python 3.12** with `venv`/`pip`. Install Python yourself if unavailable; the kit never installs Homebrew, Rust or Python globally.
2. Unzip the kit and read `README-INSTALL.md`. Optionally check the archive with `shasum -a 256 -c SHA256SUMS.txt` in the folder containing both downloads.
3. Open `Install.command`. It explains and asks before downloading the pinned Python dependencies from PyPI into your user data directory. No administrator password is needed. The Alice avatar and OpenANI weights are included; no model download is needed at runtime.
4. Open **`~/Applications/OpenANImates macOS.app`**. Right-click the character or press **F10** for the menu; use the menu's normal Close/Quit action to exit.

The app is **ad-hoc signed, not Developer ID signed and not notarized by Apple**. A locally valid signature does not establish Gatekeeper approval for a downloaded copy. If macOS blocks a trusted copy, follow [Apple's first-launch guidance](https://support.apple.com/en-us/102445); **Open Anyway**, if offered, is your explicit choice. Do not disable Gatekeeper. Alternatively, [build from source](#build-from-source).

Settings, isolated runtime, logs and caches live under `~/Library/Application Support/OpenANImates-macOS`, not inside the signed app. The installer refuses an existing destination rather than silently replacing it. The preview does not install a login item, global hotkey or AeroSpace/Astral Switcher configuration.

## What changed for macOS

- Disabled the native NSWindow shadow that could leave a trailing outline behind the transparent character.
- Reused native macOS window dragging rather than the per-frame positioning fallback.
- Reduced only the model's offscreen scene resolution to **75% per axis on macOS**. UI and logical input coordinates remain native-resolution; fine model detail can look softer.
- Included an unchanged **Alice Chan (Uniform) 1.0.2** with attribution and its own CC BY-SA 4.0 license.
- Added a clean macOS installer/launcher, explicit per-user state, bundled local motion weights and credential-scrubbed child environment.

This preview starts a transparent animated character with OpenANI CPU motion and engine physics. **Chat, voice, cloud LLMs, Telegram and account integrations are not configured.** OpenANI generates motion, not chat replies. The upstream engine retains other features in source; their presence is not a claim they were tested in this preview.

## Status and limitations

The working adaptation was exercised on Apple M4 / macOS 15.6. Intel, other macOS releases and a second physical Mac were not tested. No universal acceleration or battery-life claim is made. Local scene-scale runs were 46.37–48.34 swap FPS versus nearby baseline runs of 34.35–38.37, but earlier baselines were higher; load drift prevents a stable exact speedup claim. Lower CPU/RSS and completely smooth physical dragging have **not** been established.

The release snapshot full library run returned **80 passed / 10 failed / 20 ignored** (exit 101). Focused scale/native-input/OpenANI checks returned 11 passed and 2 ignored. See [release notes](macos/RELEASE-NOTES.md) for the actual packaging/runtime checks and remaining gaps. Do not read these results as all upstream features passing.

## Build from source

Rust **1.95.0**, native Python **3.12**, Apple's Command Line Tools and the dependencies in `Cargo.lock` are needed. Do not run a global installer just to inspect the source.

```sh
git clone --branch macos-preview https://github.com/AstralVoid736/OpenANImates-macOS.git
cd OpenANImates-macOS
cargo +1.95.0 build --locked --release --features desktop --bin openanimates-desktop
python3.12 -m unittest discover -s tests -p 'test_macos_*.py' -v
```

To assemble the same installer layout, obtain `openani-1-body.safetensors` and `openani-1-face.safetensors` from [howdeploy/OpenANI-1](https://huggingface.co/howdeploy/OpenANI-1), preserving its Apache-2.0 notices, then run:

```sh
python3.12 macos/package.py --binary target/release/openanimates-desktop   --weights /path/to/weights --output /path/to/new-installer-kit
```

The output path must not already exist. Packaging performs ad-hoc signing on the copied app, not Developer ID signing or notarization. See `macos/WEIGHTS.json` for the weight hashes used in this preview. A fresh source build may need network downloads of Rust crates; the published app does not require Rust.

## Credits and licenses

- **OpenANImates** by the upstream contributors — [MIT](LICENSE). This fork is a macOS adaptation, not original authorship of the engine. [Original English README](README.upstream.md) · [original Russian README](README.upstream.ru.md).
- **OpenANI-1** code and weights — [Apache-2.0](models/openani-1/LICENSE), with its [NOTICE](models/openani-1/NOTICE). Original model: https://huggingface.co/howdeploy/OpenANI-1.
- **Alice Chan**, creator **edisonlee55**, Uniform 1.0.2 — [CC BY-SA 4.0](assets/characters/alice-chan/LICENSE.md), [source and attribution](assets/characters/alice-chan/ADAPTATION.md). The VRM geometry/textures/rig are unchanged. Redistribution or adaptation must retain the applicable attribution/ShareAlike notices; these asset terms do not by themselves relicense unrelated application code.
- Rust dependency notices ship in `THIRD_PARTY_LICENSES.txt` and inside the app. Python dependencies are installed separately from PyPI and keep their original license notices.
