# One-time setup: Python venv, Start menu + startup shortcuts. Build the engine first: cd ..\engine; cargo build --release
$here = Split-Path -Parent $MyInvocation.MyCommand.Path
Push-Location $here
if (-not (Test-Path .venv)) { uv venv --python 3.12 .venv; uv pip install --python .venv\Scripts\python.exe -r requirements.txt }
$ws = New-Object -ComObject WScript.Shell
$lnk = $ws.CreateShortcut("$env:APPDATA\Microsoft\Windows\Start Menu\Programs\slopTranslate.lnk")
$lnk.TargetPath = "$here\.venv\Scripts\pythonw.exe"; $lnk.Arguments = "-m slopwin"; $lnk.WorkingDirectory = $here
$lnk.Description = "Hold Right Ctrl, say it sloppy, let go"; $lnk.Save()
Pop-Location
Write-Host "Done. Start it from the Start menu: slopTranslate"
