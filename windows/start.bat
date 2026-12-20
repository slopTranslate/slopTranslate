@echo off
rem Start slopTranslate for Windows (no console window). Quit from the tray icon.
start "" "%~dp0.venv\Scripts\pythonw.exe" -m slopwin
