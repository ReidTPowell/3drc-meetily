$ErrorActionPreference = 'Stop'
Set-Location -LiteralPath $PSScriptRoot
$sourceExe = Join-Path $PSScriptRoot 'target\release\meetily.exe'
if (-not (Test-Path -LiteralPath $sourceExe)) { throw 'Build first with .\build-local.ps1 -Action Build.' }
if (-not (Test-Path -LiteralPath 'local-runtime\diarization\sherpa-onnx-offline-speaker-diarization.exe')) {
    throw 'Run python prepare-diarization.py before installing this build.'
}
$destination = Join-Path $env:LOCALAPPDATA 'MeetilyScreenshots'
$installRoot = $destination
$running = Get-Process -Name meetily -ErrorAction SilentlyContinue | Where-Object {
    $_.Path -and $_.Path.StartsWith($installRoot + '\', [StringComparison]::OrdinalIgnoreCase)
}
if ($running) {
    # Never interrupt an active recording or replace its runtime resources.
    # The shortcut uses the new version on the next launch after Meetily exits.
    $destination = Join-Path $installRoot ('releases\media-' + (Get-Date -Format 'yyyyMMdd-HHmmss'))
    Write-Output 'Meetily is running. Installing alongside it; the current session will continue unchanged.'
}
New-Item -ItemType Directory -Path $destination -Force | Out-Null

# SQLite's backup API produces a consistent backup even if the official app is open.
$backupDir = Join-Path $installRoot ('backups\' + (Get-Date -Format 'yyyyMMdd-HHmmss'))
New-Item -ItemType Directory -Path $backupDir -Force | Out-Null
$env:MEETILY_BACKUP_DESTINATION = $backupDir
@'
import os,pathlib,sqlite3,shutil
source=pathlib.Path(os.environ['APPDATA'])/'com.meetily.ai'
destination=pathlib.Path(os.environ['MEETILY_BACKUP_DESTINATION'])
db=source/'meeting_minutes.sqlite'
if db.exists():
    original=sqlite3.connect(db.as_uri()+'?mode=ro',uri=True)
    backup=sqlite3.connect(destination/db.name)
    original.backup(backup)
    backup.close(); original.close()
for name in ('onboarding-status.json','analytics.json'):
    if (source/name).exists(): shutil.copy2(source/name,destination/name)
'@ | python -
if ($LASTEXITCODE -ne 0) { throw 'Meeting/settings backup failed; installation stopped.' }

Copy-Item -LiteralPath $sourceExe -Destination (Join-Path $destination 'meetily.exe')
Copy-Item -LiteralPath 'frontend\src-tauri\binaries\llama-helper-x86_64-pc-windows-msvc.exe' -Destination (Join-Path $destination 'llama-helper.exe')
Copy-Item -LiteralPath 'frontend\src-tauri\binaries\ffmpeg-x86_64-pc-windows-msvc.exe' -Destination (Join-Path $destination 'ffmpeg.exe')
foreach ($name in @('onnxruntime.dll','onnxruntime_providers_shared.dll','onnxruntime-LICENSE.txt')) {
    Copy-Item -LiteralPath (Join-Path 'frontend\src-tauri\binaries\onnxruntime' $name) -Destination (Join-Path $destination $name)
}
Copy-Item -LiteralPath 'frontend\src-tauri\templates' -Destination $destination -Recurse -Force
Copy-Item -LiteralPath 'local-runtime\diarization' -Destination $destination -Recurse -Force
Copy-Item -LiteralPath 'docs\SCREENSHOTS.md' -Destination (Join-Path $destination 'README.md')
Copy-Item -LiteralPath 'docs\SCIENTIFIC-REPORTS.md' -Destination (Join-Path $destination 'SCIENTIFIC-REPORTS.md')
Copy-Item -LiteralPath 'docs\VIDEO-IMPORT.md' -Destination (Join-Path $destination 'VIDEO-IMPORT.md')
Copy-Item -LiteralPath 'docs\SPEAKERS-AND-BACKGROUND.md' -Destination (Join-Path $destination 'SPEAKERS-AND-BACKGROUND.md')
Copy-Item -LiteralPath 'LICENSE.md' -Destination (Join-Path $destination 'MEETILY-LICENSE.md')

$shell = New-Object -ComObject WScript.Shell
$desktop = [Environment]::GetFolderPath('Desktop')
$shortcutPath = Join-Path $desktop 'Meetily Screenshots.lnk'
$shortcut = $shell.CreateShortcut($shortcutPath)
$shortcut.TargetPath = Join-Path $destination 'meetily.exe'
$shortcut.WorkingDirectory = $destination
$shortcut.Description = 'Meetily with manually controlled audio/transcription and slide-change screenshots'
$shortcut.IconLocation = (Join-Path $destination 'meetily.exe') + ',0'
$shortcut.Save()
Write-Output "Installed: $destination"
Write-Output "Shortcut: $shortcutPath"
Write-Output "Settings/database backup: $backupDir"
Write-Output 'Close the official Meetily app before opening Meetily Screenshots; they share your existing meeting data and settings.'
if ($running) { Write-Output 'After stopping and saving your recording, quit Meetily fully and reopen the desktop shortcut to load the update.' }
