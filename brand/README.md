# slopTranslate logo

The word "slop", cut straight through. Black tile, off-white letters (#0a0a0a, #f5f5f5).

- `icon.svg`: the app icon master (1024, macOS squircle).
- `icon-small.svg`: the same mark tuned for 16 and 32 px (bigger word, thicker cut). Used for those sizes in `AppIcon.icns` and as `favicon.svg`.
- `wordmark.svg`: "slop" cut through, running into "Translate" (app sidebar, site header).
- `menubar.svg`, `menubar-rec.svg`: an unused menu bar version of the logo. The menu bar keeps the original scribble-to-line mark, drawn in code (`MenuBarGlyph` in `app/Sources/UI/Ink.swift`).
- `AppIcon.icns`, `icon-1024.png`: built from the masters.

Letters are outlines of Inter Display Black (SIL Open Font License, https://github.com/rsms/inter), so no font is needed to render them.

Regenerate: `src/glyphs.py` extracts the outlines (needs fonttools and the Inter OTFs), `src/make.py` and `src/final.py` write the SVGs, `src/ras.sh` rasterizes with headless Chrome, then `iconutil -c icns AppIcon.iconset`.
