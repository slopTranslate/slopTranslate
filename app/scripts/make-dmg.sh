#!/bin/bash
# Build a drag-to-Applications DMG from a built slopTranslate.app.
#
#   app/scripts/make-dmg.sh <path/to/slopTranslate.app> <output-dir>
#
# Output: <output-dir>/slopTranslate-<version>.dmg (version from the app's Info.plist).
# The volume is named "slopTranslate" and holds the app plus an Applications symlink.
# The input .app is only read, never modified.
#
# hdiutil is CPU/disk heavy. On a shared machine run it through the lock:
#   ~/.claude/scripts/heavy-lock.sh app/scripts/make-dmg.sh <app> <out>
set -euo pipefail

usage() { echo "usage: $0 <path/to/slopTranslate.app> <output-dir>" >&2; exit 64; }
[ $# -eq 2 ] || usage

APP_IN="${1%/}"
OUT_DIR="$2"
VOLNAME="slopTranslate"

[ -d "$APP_IN" ] || { echo "error: no app bundle at $APP_IN" >&2; exit 66; }
[ -f "$APP_IN/Contents/Info.plist" ] || { echo "error: $APP_IN has no Contents/Info.plist" >&2; exit 66; }

APP_NAME="$(basename "$APP_IN")"
VERSION="$(/usr/libexec/PlistBuddy -c 'Print :CFBundleShortVersionString' "$APP_IN/Contents/Info.plist" 2>/dev/null || echo 0)"
mkdir -p "$OUT_DIR"
OUT_DIR="$(cd "$OUT_DIR" && pwd)"
DMG="$OUT_DIR/$VOLNAME-$VERSION.dmg"

# Refuse to run if a volume with the same name is mounted (hdiutil would pick "slopTranslate 1").
if [ -d "/Volumes/$VOLNAME" ]; then
  echo "error: /Volumes/$VOLNAME is already mounted; eject it first" >&2; exit 75
fi

STAGE="$(mktemp -d "${TMPDIR:-/tmp}/sloptranslate-dmg.XXXXXX")"
cleanup() { rm -rf "$STAGE"; }
trap cleanup EXIT

# Stage: a copy of the app (ditto keeps signatures, xattrs and symlinks) + Applications link.
ditto "$APP_IN" "$STAGE/$APP_NAME"
ln -s /Applications "$STAGE/Applications"

# ---------------------------------------------------------------------------
# Signing + notarization: uncomment once the Apple Developer account exists.
# One-time setup:
#   1. Create a "Developer ID Application" certificate in Xcode > Settings > Accounts
#      (or developer.apple.com > Certificates) and install it in the login keychain.
#   2. Save notary credentials in the keychain (app-specific password from appleid.apple.com):
#        xcrun notarytool store-credentials sloptranslate-notary \
#          --apple-id "you@example.com" --team-id "TEAMID" --password "app-specific-password"
#
# DEV_ID="Developer ID Application: Your Name (TEAMID)"
# ENTITLEMENTS="$(dirname "$0")/../Support/slopTranslate.entitlements"
#
# Sign the staged app (hardened runtime + secure timestamp are required for notarization):
# codesign --force --deep --options runtime --timestamp \
#   --entitlements "$ENTITLEMENTS" --sign "$DEV_ID" "$STAGE/$APP_NAME"
# codesign --verify --strict --verbose=2 "$STAGE/$APP_NAME"
# ---------------------------------------------------------------------------

rm -f "$DMG"
hdiutil create -quiet -volname "$VOLNAME" -srcfolder "$STAGE" -fs HFS+ -format UDZO \
  -imagekey zlib-level=9 -ov "$DMG"

# ---------------------------------------------------------------------------
# Continue here once signing is on: sign the DMG, notarize, staple.
# codesign --force --timestamp --sign "$DEV_ID" "$DMG"
# xcrun notarytool submit "$DMG" --keychain-profile sloptranslate-notary --wait
# xcrun stapler staple "$DMG"
# xcrun stapler validate "$DMG"
# spctl --assess --type open --context context:primary-signature --verbose=2 "$DMG"
# ---------------------------------------------------------------------------

hdiutil verify -quiet "$DMG"
echo "$DMG ($(du -h "$DMG" | cut -f1 | tr -d ' '))"
