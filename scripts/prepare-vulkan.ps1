$ErrorActionPreference = 'Continue'
$repositoryRoot = Split-Path -Parent $PSScriptRoot
$toolsRoot = Join-Path (Split-Path -Parent $repositoryRoot) 'build-tools\vulkan-auto'
$vswherePath = Join-Path ${env:ProgramFiles(x86)} 'Microsoft Visual Studio\Installer\vswhere.exe'
$visualStudioPath = & $vswherePath -latest -products '*' -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath
& (Join-Path $visualStudioPath 'Common7\Tools\Launch-VsDevShell.ps1') -VsInstallationPath $visualStudioPath -Arch amd64 -HostArch amd64 -SkipAutomaticLocation
$cmakeDirectory = Join-Path $visualStudioPath 'Common7\IDE\CommonExtensions\Microsoft\CMake\CMake\bin'
$env:PATH = "$cmakeDirectory;$env:PATH"
python (Join-Path $PSScriptRoot 'prepare-vulkan-tools.py')
if ($LASTEXITCODE -ne 0) { throw 'Source preparation failed.' }
Copy-Item -LiteralPath (Join-Path $PSScriptRoot 'vulkan-1.def') -Destination (Join-Path $toolsRoot 'vulkan-1.def')
& lib.exe /nologo /machine:x64 "/def:$toolsRoot\vulkan-1.def" "/out:$toolsRoot\SDK\Lib\vulkan-1.lib"
if ($LASTEXITCODE -ne 0) { throw 'Vulkan import library failed.' }
& cmake.exe -S "$toolsRoot\shaderc" -B "$toolsRoot\shaderc-build" -G 'Visual Studio 17 2022' -A x64 -DSHADERC_SKIP_TESTS=ON -DSHADERC_SKIP_EXAMPLES=ON -DSPIRV_SKIP_TESTS=ON -DSPIRV_SKIP_EXECUTABLES=ON -DENABLE_GLSLANG_BINARIES=OFF -DGLSLANG_TESTS=OFF -DBUILD_SHARED_LIBS=OFF -DSHADERC_ENABLE_SHARED_CRT=ON
if ($LASTEXITCODE -ne 0) { throw 'Shader compiler configure failed.' }
& cmake.exe --build "$toolsRoot\shaderc-build" --config Release --target glslc_exe --parallel 8
if ($LASTEXITCODE -ne 0) { throw 'Shader compiler build failed.' }
Copy-Item -LiteralPath "$toolsRoot\shaderc-build\glslc\Release\glslc.exe" -Destination "$toolsRoot\SDK\Bin\glslc.exe"
& "$toolsRoot\SDK\Bin\glslc.exe" --version
