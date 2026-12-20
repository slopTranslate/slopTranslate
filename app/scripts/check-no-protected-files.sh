#!/bin/sh
# Fails if app code names a macOS-protected folder outside ProjectDetector's block list.
# Reading Documents/Desktop/Downloads/iCloud triggers a file-access prompt; the app must never do it by default.
cd "$(dirname "$0")/.." || exit 1
hits=$(grep -rnE '"(Documents|Desktop|Downloads|Library/Mobile Documents|Library/CloudStorage)"' Sources \
  | grep -v 'Sources/Context/ProjectDetector.swift:.*protectedDirs' \
  | grep -v 'Sources/Test/')
if [ -n "$hits" ]; then echo "error: code names a protected folder (triggers macOS file-access prompt):"; echo "$hits"; exit 1; fi
grep -q 'Settings.shared.readProjectFiles' Sources/Context/ContextCapture.swift || { echo "error: project file reading is no longer behind the opt-in toggle"; exit 1; }
echo "file-access check: ok"
