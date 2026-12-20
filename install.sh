#!/bin/sh
# slopTranslate installer.
#
#   curl -fsSL https://sloptranslate.com/install | sh
#
# Downloads the latest release from GitHub, puts slopTranslate.app in /Applications and opens it.
# Read it first if you like: it's short, and it never asks for your password.
#
# Knobs (put them before `sh`, e.g. `| SLOP_DIR=~/Applications sh`):
#   SLOP_DIR=path       install somewhere else (default /Applications, or ~/Applications if that isn't writable)
#   SLOP_VERSION=0.1.0  install a specific release instead of the latest
#   SLOP_NO_OPEN=1      install but don't open the app
#   SLOP_REPO=owner/x   download from a fork
#   SLOP_URL=url        download the zip from anywhere else (a mirror, or a local test server)
set -eu

REPO="${SLOP_REPO:-slopTranslate/slopTranslate}"
APP_NAME="slopTranslate.app"
BUNDLE_ID="dev.sloptranslate.app"

say()  { printf '%s\n' "$*"; }
fail() { printf 'slopTranslate: %s\n' "$*" >&2; exit 1; }

# 1. Is this Mac supported?
[ "$(uname -s)" = "Darwin" ] || fail "this is a Mac app (macOS 26 or newer)."
[ "$(uname -m)" = "arm64" ] || fail "needs an Apple silicon Mac (M1 or newer)."
major=$(sw_vers -productVersion | cut -d. -f1)
[ "$major" -ge 26 ] 2>/dev/null || fail "needs macOS 26 or newer (this Mac has $(sw_vers -productVersion))."

# 2. Where it goes
if [ -n "${SLOP_DIR:-}" ]; then
  DIR="$SLOP_DIR"
elif [ -w /Applications ]; then
  DIR=/Applications
else
  DIR="$HOME/Applications"
fi
mkdir -p "$DIR" || fail "can't create $DIR"

if [ -n "${SLOP_URL:-}" ]; then
  URL="$SLOP_URL"
elif [ -n "${SLOP_VERSION:-}" ]; then
  URL="https://github.com/$REPO/releases/download/v${SLOP_VERSION#v}/slopTranslate.zip"
else
  URL="https://github.com/$REPO/releases/latest/download/slopTranslate.zip"
fi

# 3. Download and unpack in a temp folder (cleaned up on exit)
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT INT TERM
say "Downloading slopTranslate..."
curl -fL --progress-bar -o "$tmp/slopTranslate.zip" "$URL" || fail "download failed ($URL)."
ditto -x -k "$tmp/slopTranslate.zip" "$tmp/x" || fail "the download is damaged, try again."
[ -d "$tmp/x/$APP_NAME" ] || fail "the download has no $APP_NAME in it."
codesign --verify --strict "$tmp/x/$APP_NAME" 2>/dev/null || fail "the app's signature doesn't check out, not installing it."

# 4. Replace an older copy (quit it first, politely)
updating=""
if [ -e "$DIR/$APP_NAME" ]; then
  updating=1
  if [ "$(osascript -e "application id \"$BUNDLE_ID\" is running" 2>/dev/null)" = "true" ]; then
    say "Quitting the running slopTranslate..."
    osascript -e "tell application id \"$BUNDLE_ID\" to quit" >/dev/null 2>&1 || true
    sleep 1
  fi
  rm -rf "$DIR/$APP_NAME" || fail "can't replace $DIR/$APP_NAME"
fi
mv "$tmp/x/$APP_NAME" "$DIR/" || fail "can't move the app into $DIR"
# curl downloads aren't quarantined, so Gatekeeper won't block the first launch; this is belt and braces.
xattr -dr com.apple.quarantine "$DIR/$APP_NAME" 2>/dev/null || true

say ""
say "Installed: $DIR/$APP_NAME"
if [ -n "$updating" ]; then
  say "Updated. If holding Fn stops working, open System Settings > Privacy & Security > Accessibility,"
  say "remove slopTranslate with the minus button, and allow it again when the app asks."
fi
say ""
say "Next:"
say "  1. Allow the Microphone and Accessibility when it asks (that's how it hears you and pastes)."
say "  2. Paste a free Cerebras key: https://cloud.cerebras.ai  (Groq, OpenRouter, OpenAI work too)."
say "  3. Hold Fn, yap, let go."

if [ -z "${SLOP_NO_OPEN:-}" ]; then
  open "$DIR/$APP_NAME"
fi
