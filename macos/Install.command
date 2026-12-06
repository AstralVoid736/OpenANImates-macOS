#!/bin/sh
# Explicit opt-in; no package command is reached on EOF or refusal.
set -eu
umask 077
HERE=$(CDPATH= cd -- "$(/usr/bin/dirname -- "$0")" && pwd -P)
BOOTSTRAP=
PENDING=
REUSE=0
ALLOW=0
for argument do
    if [ -n "$PENDING" ]; then
        BOOTSTRAP=$argument
        PENDING=
        continue
    fi
    case "$argument" in
        --python) PENDING=python ;;
        --reuse-python) PENDING=python; REUSE=1 ;;
        --allow-downloads) ALLOW=1 ;;
        -h|--help)
            printf '%s\n' 'Usage: Install.command [--app PATH] [--destination PATH] [--data-dir PATH] [--python PATH | --reuse-python PATH] [--allow-downloads]' 'Normal setup requires native macOS arm64 Python 3.12 and explicit PyPI download confirmation.' 'Offline --reuse-python validates an existing exact-lock environment, with no pip or dependency copies.'
            exit 0 ;;
    esac
done
if [ "$REUSE" -eq 0 ]; then
    printf '%s\n' \
        'OpenANImates macOS — non-notarized Apple Silicon preview.' \
        'This copies the app to ~/Applications (or --destination) without replacing an existing app.' \
        'Python packages are downloaded ONLY from PyPI: https://pypi.org/simple' \
        'The exact 13 pinned packages include PyTorch; downloads and local storage can require several GB.' \
        'A private venv, cache, logs and runtime data use ~/Library/Application Support/OpenANImates-macOS (or --data-dir).' \
        'No global Python/Homebrew/Rust install, sudo, account login or additional macOS permissions are requested.' \
        'Type DOWNLOAD to consent, or anything else to stop with no changes:'
    IFS= read -r CONSENT || CONSENT=
    if [ "$CONSENT" != DOWNLOAD ]; then
        printf '%s\n' 'Cancelled. No changes made.' >&2
        exit 1
    fi
    if [ "$ALLOW" -eq 0 ]; then set -- "$@" --allow-downloads; fi
fi
if [ -z "$BOOTSTRAP" ]; then
    for candidate in \
        /Library/Frameworks/Python.framework/Versions/3.12/bin/python3.12 \
        /opt/homebrew/bin/python3.12 /usr/local/bin/python3.12; do
        if [ -x "$candidate" ]; then BOOTSTRAP=$candidate; break; fi
    done
fi
if [ -z "$BOOTSTRAP" ] || [ ! -x "$BOOTSTRAP" ]; then
    printf '%s\n' 'Python 3.12 not found. Install native macOS arm64 Python 3.12 from python.org, then rerun Install.command --python /absolute/path/to/python3.12.' >&2
    exit 1
fi
exec /usr/bin/env -i PATH=/usr/bin:/bin:/usr/sbin:/sbin HOME="$HOME" \
    LANG="${LANG:-en_US.UTF-8}" \
    "$BOOTSTRAP" -I -B "$HERE/install.py" "$@"
