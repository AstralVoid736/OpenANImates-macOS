# OpenANImates macOS preview — installation

Apple Silicon (arm64), macOS 15+, native CPython 3.12 with venv/pip.
This kit is not a standalone self-contained Python distribution. It includes the prebuilt Rust desktop, Alice avatar and body/face OpenANI weights; Python itself must already be installed.

1. Read the release notes and verify the downloaded ZIP against SHA256SUMS.txt.
2. Open Install.command in the extracted kit. Confirm only if you want the pinned dependencies downloaded from PyPI into your per-user runtime. No sudo, Homebrew changes or global pip installation.
3. Open ~/Applications/OpenANImates macOS.app. Menu: right-click or F10; normal Quit/Close exits the character.

The app is ad-hoc signed, not Developer ID signed and not notarized. macOS may block first launch after download. For a trusted copy follow https://support.apple.com/en-us/102445 ; Open Anyway, if offered, is your choice. Never disable Gatekeeper. Source-build fallback: https://github.com/AstralVoid736/OpenANImates-macOS/tree/v0.0.1-macos-preview.1#build-from-source .

The installer refuses to overwrite an existing destination, including a symlink. To replace a preview, first close it, move the old app yourself, then run the new installer. User state stays in ~/Library/Application Support/OpenANImates-macOS; keep a backup if valuable. It is not stored inside the signed app. There is no login item, daemon or automatic updater.

Runtime motion is offline: weights are bundled. Chat/LLM, voice, Telegram and accounts are unconfigured. Python dependencies require network only during explicit initial setup. For an existing compatible environment, advanced users can invoke install.py --reuse-python /absolute/path/to/python; the installer checks its pinned distributions before using it. See python3.12 install.py --help for custom destination/data-directory options.

Русский: нужен Mac Apple Silicon, macOS 15+ и нативный Python 3.12. Откройте Install.command, прочитайте запрос перед загрузкой зависимостей из PyPI. Затем запустите ~/Applications/OpenANImates macOS.app. Настройки и Python — только в пользовательской папке; глобальные сочетания клавиш не устанавливаются. Это тестовая сборка без notarization Apple. Не отключайте Gatekeeper.
