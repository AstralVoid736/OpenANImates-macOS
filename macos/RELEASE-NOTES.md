# 0.0.1-macos-preview.1

Non-notarized Apple Silicon preview of the macOS adaptation of OpenANImates.
Upstream base: 3d9475d40e8dac9f574f5fe17c898b5f8a362b4c.

## Included

- macOS native window-shadow fix and native drag route.
- 75% per-axis model-only offscreen scene scale on macOS, with a possible fine-detail softness tradeoff. Native UI/logical input retained.
- Unmodified Alice Chan Uniform 1.0.2 by edisonlee55 (CC BY-SA 4.0, complete notices included).
- OpenANI-1 CPU motion with bundled body/face safetensors weights and Apache-2.0 notices.
- Per-user installer/launcher; no bundled personal profile, API credentials, global hotkey, login item, daemon or automatic updater.

## Requirements and signing

Apple Silicon arm64, macOS 15+, native CPython 3.12 with venv/pip. Python dependencies download from PyPI only after explicit setup consent. Python itself is not installed by the kit. The app is ad-hoc signed, not Developer ID signed and not notarized. Local signature verification is not Gatekeeper acceptance of a quarantined download. See README-INSTALL.md and Apple's guidance: https://support.apple.com/en-us/102445 . Never disable Gatekeeper.

## Test status

A clean task-owned source snapshot was rebuilt with existing Rust 1.95.0 and Cargo.lock, without reinstalling the user's working copy. Focused scale/native-input/OpenANI tests were rerun. The **28 installer/packager tests passed on native Python 3.12**; they use synthetic disposable fixtures, separate from live application checks.

The signed kit was installed into a separate path containing spaces and non-ASCII characters, using `--reuse-python` with an existing exact-lock native Python 3.12 environment. The relocated bundle displayed Alice with transparent pixels and changing poses; two launches ended through native Quit with exit 0, no remaining owned process group, and unchanged bundle files. The launcher passes its fresh private profile through `OPENANIMATES_PROFILE`, the variable read by the Rust desktop. A fresh PyPI dependency installation was **not** exercised; the offline reuse test is not a clean-machine test.

The full library run for this snapshot returned **80 passed / 10 failed / 20 ignored** (exit 101), not a green full suite. Failures: dance catalog completion; avatar package atomic switch/path canonicalization; back stance; cross-body hand drag; imported hand/hem folding; live release continuity; outfit manifest timing; tagged cloth/hair/expressions; scene gesture movement; stance progress reversal. The earlier working-copy history recorded 77/9/20; it is not substituted for this new result. These failures have not all been diagnosed, and no claim is made that every one is pre-existing or irrelevant.

## Remaining limitations

- Only local Apple M4 / macOS 15.6 is exercised; no Intel build or second physical Mac acceptance.
- Performance is workload-dependent. Scale runs were 46.37–48.34 swap FPS versus nearby 34.35–38.37 baselines, with higher earlier baselines. This does not establish a constant speedup, lower CPU/RSS, better battery life or unique-pose FPS.
- Smooth physical drag/release/re-entry still needs user acceptance. Selecting the native drag path does not prove that all perceived lag disappeared.
- Chat, voice, cloud LLMs, Telegram, account integrations and third-party global shortcuts are unconfigured. OpenANI is motion, not chat.
- Material/physics compatibility is a bounded smoke check, not exact parity for all avatar materials/collisions. An OpenGL texture-unit warning has been observed.
- No clean-machine or Apple notarization acceptance is implied by local fixture tests, signing or launch.

This is a test release for feedback, not a fully validated stable distribution.
