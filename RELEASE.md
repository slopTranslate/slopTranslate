# Making the slopTranslate DMG

To build it you need a Mac on macOS 26 or later with Apple silicon, Xcode command line tools, Rust (`rustup`), and an Apple Developer account.

## Once

1. In Xcode > Settings > Accounts, make a **Developer ID Application** certificate. Check that it is in your keychain:
   ```
   security find-identity -v -p codesigning | grep "Developer ID Application"
   ```
2. Store notarization credentials, using an app-specific password from account.apple.com:
   ```
   xcrun notarytool store-credentials slop --apple-id YOUR_APPLE_ID --team-id YOUR_TEAM_ID
   ```

## Each release

```
git pull
cd app
SIGN_ID="Developer ID Application: Your Name (TEAMID)" NOTARY_PROFILE=slop ./scripts/release.sh
```

The script:
1. builds the Rust engine and the app
2. runs the app unit tests
3. signs the app with the hardened runtime and a secure timestamp
4. notarizes and staples the app
5. builds `app/release/slopTranslate-<version>.dmg` with an Applications shortcut
6. signs, notarizes and staples the DMG, then checks it with Gatekeeper

The version comes from `CFBundleShortVersionString` in `app/Support/Info.plist` (currently 0.1.0). Bump it before each release.

Running it without `SIGN_ID` and `NOTARY_PROFILE` makes a local test DMG signed with the self-signed dev identity. Use that to check the steps, never to share.

## Check before sending

- Open the DMG on a second Mac, or a fresh user account, and drag the app to Applications. It should open without a Gatekeeper warning.
- First run should ask for Microphone and Accessibility only, then show onboarding for the API key.
- Hold Fn, say "make it pop", and let go: a prompt should paste into a text field.
