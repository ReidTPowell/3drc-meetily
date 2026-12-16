param(
    [ValidateSet('Check', 'Test', 'Build', 'Dev')]
    [string]$Action = 'Build'
)
$ErrorActionPreference = 'Stop'
function Invoke-Checked([string]$Executable, [string[]]$Arguments) {
    # Windows PowerShell 5 treats redirected native stderr (including warnings) as
    # ErrorRecords. Judge native tools by their exit code rather than that stream.
    $ErrorActionPreference = 'Continue'
    & $Executable @Arguments
    if ($LASTEXITCODE -ne 0) { throw "$Executable failed with exit code $LASTEXITCODE" }
}
Set-Location -LiteralPath $PSScriptRoot

# Set tools for this process only; do not change the user's global PATH.
$cargoBin = Join-Path $env:USERPROFILE '.cargo\bin'
$gitBin = Join-Path $env:LOCALAPPDATA 'Programs\Git\cmd'
$vswhere = Join-Path ${env:ProgramFiles(x86)} 'Microsoft Visual Studio\Installer\vswhere.exe'
if (-not (Test-Path -LiteralPath $vswhere)) { throw 'Install Visual Studio Build Tools with Desktop development with C++.' }
$vsPath = & $vswhere -latest -products '*' -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath
if (-not $vsPath) { throw 'Visual Studio C++ build tools are missing.' }
& (Join-Path $vsPath 'Common7\Tools\Launch-VsDevShell.ps1') -VsInstallationPath $vsPath -Arch amd64 -HostArch amd64 -SkipAutomaticLocation
$cmakeBin = Join-Path $vsPath 'Common7\IDE\CommonExtensions\Microsoft\CMake\CMake\bin'
$env:PATH = "$cargoBin;$gitBin;$cmakeBin;$env:PATH"
if (-not (Get-Command cmake -ErrorAction SilentlyContinue)) { throw 'CMake is required.' }
if (-not $env:LIBCLANG_PATH) {
    $clangCandidate = Join-Path (Split-Path -Parent $PSScriptRoot) 'build-tools\libclang\clang\native'
    if (Test-Path -LiteralPath (Join-Path $clangCandidate 'libclang.dll')) { $env:LIBCLANG_PATH = $clangCandidate }
}
$env:TAURI_GPU_FEATURE = 'none'
$env:NEXT_TELEMETRY_DISABLED = '1'
# Strip local user directory names from release compiler diagnostics and panic paths.
if ($Action -eq 'Build') {
    $env:CARGO_ENCODED_RUSTFLAGS = "--remap-path-prefix=$env:USERPROFILE=C:\Build"
    # Native assertions also embed __FILE__; MSVC's trim switch covers those.
    $nativePrivacyFlags = "/d1trimfile:$env:USERPROFILE\ /pathmap:$env:USERPROFILE=C:\Build /experimental:deterministic"
    $env:CFLAGS = $nativePrivacyFlags
    $env:CXXFLAGS = $nativePrivacyFlags
    # CMake-based dependencies can override CFLAGS; CL consumes this directly.
    $env:_CL_ = "/d1trimfile:$env:USERPROFILE /pathmap:$env:USERPROFILE=C:\Build /experimental:deterministic"
}

# Meetily stages and verifies ONNX Runtime itself. With load-dynamic enabled,
# this prevents ort-sys from downloading/copying a second runtime during tests.
$env:ORT_LIB_LOCATION = Join-Path $PSScriptRoot 'frontend\src-tauri\binaries\onnxruntime'

# Official Windows 0.5.0 builds embedded CRLF migration text. SQLx hashes that
# exact text; archives use LF. Match the Windows release without changing any SQL
# or editing the checksums stored in an existing user's database.
Get-ChildItem -LiteralPath 'frontend\src-tauri\migrations' -Filter '*.sql' | ForEach-Object {
    $migrationText = [IO.File]::ReadAllText($_.FullName)
    $windowsText = $migrationText.Replace("`r`n", "`n").Replace("`n", "`r`n")
    if ($migrationText -cne $windowsText) {
        [IO.File]::WriteAllText($_.FullName, $windowsText, (New-Object Text.UTF8Encoding($false)))
    }
}

# Build the helper from this checkout before staging it, as required by BUILDING.md.
Invoke-Checked cargo @('build', '-p', 'llama-helper', '--release')
$hostLine = & rustc -vV | Select-String '^host: '
$hostTriple = $hostLine.ToString().Substring(6).Trim()
New-Item -ItemType Directory -Path 'frontend\src-tauri\binaries' -Force | Out-Null
Copy-Item -LiteralPath 'target\release\llama-helper.exe' -Destination "frontend\src-tauri\binaries\llama-helper-$hostTriple.exe"

if ($Action -eq 'Check') {
    Invoke-Checked cargo @('check', '-p', 'meetily', '--locked')
} elseif ($Action -eq 'Test') {
    $testMessages = Invoke-Checked cargo @('test', '-p', 'meetily', '--lib', '--no-run', '--locked', '--message-format=json') |
        ForEach-Object { try { $buildMessage = $_ | ConvertFrom-Json; if ($buildMessage.reason -eq "compiler-message" -and $buildMessage.message.level -eq "error") { Write-Host $buildMessage.message.rendered }; $buildMessage } catch { } }
    $testBinary = ($testMessages | Where-Object { $_.reason -eq 'compiler-artifact' -and $_.profile.test -and $_.executable } | Select-Object -Last 1).executable
    if (-not $testBinary) { throw 'Cargo did not report a native test executable.' }
    Write-Output "Native test executable: $testBinary"
    # A library test executable does not inherit Tauri's application manifest.
    # Wry imports Common Controls v6 functions, so embed that dependency explicitly.
    $manifestPath = Join-Path $PSScriptRoot 'frontend\tests\fixtures\native-tests.manifest'
    Invoke-Checked mt.exe @('-nologo', '-manifest', $manifestPath, "-outputresource:$testBinary;#1")
    Invoke-Checked $testBinary @('codex_provider::')
    Invoke-Checked $testBinary @('provider_connections::')
    Invoke-Checked $testBinary @('secrets::')
    Invoke-Checked $testBinary @('transcript_sources::')
    Invoke-Checked $testBinary @('screenshots::')
    Invoke-Checked $testBinary @('scientific_report::')
    Invoke-Checked $testBinary @('summary::templates::')
    Invoke-Checked $testBinary @('summary::llm_client::')
    Invoke-Checked $testBinary @('audio::media_import::')
    Invoke-Checked $testBinary @('audio::import::tests::')
    Invoke-Checked $testBinary @('speakers::tests::')
} else {
    Push-Location -LiteralPath 'frontend'
    try {
        if ($Action -eq 'Dev') { Invoke-Checked npx.cmd @('--yes', 'pnpm@9.15.9', 'run', 'tauri:dev') }
        else { Invoke-Checked npx.cmd @('--yes', 'pnpm@9.15.9', 'run', 'tauri:build:local') }
    } finally { Pop-Location }
}
if ($LASTEXITCODE -ne 0) { throw "$Action failed with exit code $LASTEXITCODE" }
