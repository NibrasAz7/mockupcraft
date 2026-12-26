$ErrorActionPreference = 'Stop'
Set-Location "$PSScriptRoot\.."
$metadata = cargo metadata --locked --format-version 1 --filter-platform x86_64-pc-windows-msvc | ConvertFrom-Json
if ($LASTEXITCODE) { throw 'Cannot read Cargo dependencies' }
$version = ($metadata.packages | Where-Object id -eq $metadata.resolve.root).version
if (!$version) { throw 'Missing package version' }
$base = "MockupCraft-$version-Windows-x64"
$package = 'target\windows-package'
$dist = 'target\dist'
# Stage a new directory so a previous build can never add files to the installer.
New-Item -ItemType Directory -Path $package, $dist | Out-Null
Copy-Item target\release\mockupcraft.exe, packaging\MockupCraft.ico, README.md, LICENSE, NOTICE, DESIGNER-*.md, assets\templates\ATTRIBUTION.md, assets\fonts\*.txt $package
foreach ($dep in $metadata.packages) {
    if (!$dep.source) { continue }
    $dir = Split-Path $dep.manifest_path
    $files = Get-ChildItem -Path "$dir\*" -File -Include 'LICENSE*','NOTICE*','COPYING*'
    if ($files) {
        $dest = New-Item -ItemType Directory -Path "$package\licenses\$($dep.name)-$($dep.version)" -Force
        $files | Copy-Item -Destination $dest.FullName
    }
}
Compress-Archive -Path "$package\*" -DestinationPath "$dist\$base-Portable.zip"
& "${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe" "/DAppVersion=$version" packaging\windows.iss
if ($LASTEXITCODE) { throw 'Installer compilation failed' }
$assets = Get-Item "$dist\$base-Portable.zip", "$dist\$base-Setup.exe"
$lines = $assets | ForEach-Object {
    (Get-FileHash $_.FullName -Algorithm SHA256).Hash.ToLowerInvariant() + '  ' + $_.Name
}
[System.IO.File]::WriteAllText("$PSScriptRoot\..\$dist\SHA256SUMS.txt", ($lines -join "`n") + "`n", [System.Text.Encoding]::ASCII)
