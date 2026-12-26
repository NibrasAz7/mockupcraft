$ErrorActionPreference = 'Stop'
if ($env:RUNNER_ENVIRONMENT -ne 'github-hosted') { throw 'Use a disposable GitHub-hosted runner' }
$dir = Join-Path $env:RUNNER_TEMP 'MockupCraft Test'
$shortcut = Join-Path ([Environment]::GetFolderPath('Programs')) 'MockupCraft.lnk'
if ((Test-Path $dir) -or (Test-Path $shortcut)) { throw 'Existing installation detected' }
$setup = Get-Item target\dist\*-Setup.exe
$silent = '/VERYSILENT /SUPPRESSMSGBOXES /NORESTART'
$process = Start-Process $setup.FullName -ArgumentList "$silent /DIR=`"$dir`"" -PassThru -Wait
if ($process.ExitCode -ne 0) { throw "Setup failed: $($process.ExitCode)" }
$exe = Join-Path $dir 'mockupcraft.exe'
if (!(Test-Path $shortcut)) { throw 'Missing Start menu shortcut' }
if ((Get-FileHash $exe).Hash -ne (Get-FileHash target\release\mockupcraft.exe).Hash) {
    throw 'Installed executable differs from the tested build'
}
Expand-Archive (Get-Item target\dist\*-Portable.zip).FullName "$env:RUNNER_TEMP\portable"
if ((Get-FileHash "$env:RUNNER_TEMP\portable\mockupcraft.exe").Hash -ne (Get-FileHash $exe).Hash) {
    throw 'Portable executable differs from the installed build'
}
$uninstall = Get-Item "$dir\unins*.exe"
$process = Start-Process $uninstall.FullName -ArgumentList $silent -PassThru -Wait
if ($process.ExitCode -ne 0) { throw 'Uninstall failed' }
$deadline = (Get-Date).AddSeconds(30)
while (((Test-Path $exe) -or (Test-Path $shortcut)) -and (Get-Date) -lt $deadline) { Start-Sleep 1 }
if ((Test-Path $exe) -or (Test-Path $shortcut)) { throw 'Uninstall left files or shortcuts' }
