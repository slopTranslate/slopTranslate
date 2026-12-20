#!/bin/sh
# Build, sign, notarize and package slopTranslate as a DMG.
#
#   SIGN_ID="Developer ID Application: Name (TEAMID)" NOTARY_PROFILE=slop ./scripts/release.sh
#
# NOTARY_PROFILE is a notarytool keychain profile, made once with:
#   xcrun notarytool store-credentials slop --apple-id you@example.com --team-id TEAMID
# Leave NOTARY_PROFILE unset to build and package without notarizing (a local test DMG).
#
#   SIGN_ID=- ./scripts/release.sh
# builds the free ad-hoc release (no Apple account) that the one-line installer (install.sh) downloads.
# Output: release/slopTranslate.zip (the installer's asset) and release/slopTranslate-VERSION.dmg.
set -eu
cd "$(dirname "$0")/.."

# Without SIGN_ID: a local test build with the self-signed identity (make identity); not for sharing.
SIGN_ID="${SIGN_ID:-}"
VERSION=$(/usr/libexec/PlistBuddy -c "Print CFBundleShortVersionString" Support/Info.plist)
OUT=release
APP="$OUT/slopTranslate.app"
DMG="$OUT/slopTranslate-$VERSION.dmg"

echo "== engine"
(cd ../engine && cargo build --release)

echo "== app (${SIGN_ID:-local test identity})"
rm -rf "$OUT"
if [ -n "$SIGN_ID" ]; then make BUILD="$OUT" SIGN_ID="$SIGN_ID"; else make BUILD="$OUT"; fi
make BUILD="$OUT" unit
codesign --verify --deep --strict "$APP"

if [ -n "${NOTARY_PROFILE:-}" ]; then
  [ -n "$SIGN_ID" ] || { echo "notarizing needs SIGN_ID (Developer ID Application)"; exit 1; }
  echo "== notarize app"
  ditto -c -k --keepParent "$APP" "$OUT/app.zip"
  xcrun notarytool submit "$OUT/app.zip" --keychain-profile "$NOTARY_PROFILE" --wait
  xcrun stapler staple "$APP"
  rm "$OUT/app.zip"
fi

echo "== zip"
ditto -c -k --keepParent "$APP" "$OUT/slopTranslate.zip"

echo "== dmg"
STAGE="$OUT/dmg"
mkdir -p "$STAGE"
cp -R "$APP" "$STAGE/"
ln -s /Applications "$STAGE/Applications"
hdiutil create -volname "slopTranslate" -srcfolder "$STAGE" -ov -format UDZO "$DMG" >/dev/null
rm -rf "$STAGE"
[ -n "$SIGN_ID" ] && [ "$SIGN_ID" != "-" ] && codesign --force --sign "$SIGN_ID" $( [ -n "${NOTARY_PROFILE:-}" ] && echo --timestamp ) "$DMG"

if [ -n "${NOTARY_PROFILE:-}" ]; then
  echo "== notarize dmg"
  xcrun notarytool submit "$DMG" --keychain-profile "$NOTARY_PROFILE" --wait
  xcrun stapler staple "$DMG"
  spctl --assess --type open --context context:primary-signature -v "$DMG"
fi

echo "done: $OUT/slopTranslate.zip and $DMG"
