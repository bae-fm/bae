# Start the Windows app through the launcher of a portable copy, wait for its
# window, save a picture of the window and close the app. Fails when the app
# exits or shows no window within a minute.
# Usage: start-windows-app.ps1 LAUNCHER PICTURE
param([Parameter(Mandatory)][string]$Launcher, [Parameter(Mandatory)][string]$Picture)
$ErrorActionPreference = 'Stop'
. "$PSScriptRoot/windows-app.ps1"

$userHome = New-Item -ItemType Directory -Path "$env:RUNNER_TEMP\bae-home"
foreach ($name in 'USERPROFILE', 'HOME', 'APPDATA', 'LOCALAPPDATA') {
    Set-Item "env:$name" $userHome.FullName
}
# The app finds no library of the runner's own tools.
$env:PATH = "$env:SystemRoot\System32;$env:SystemRoot"

# The launcher starts the program of the same name under current\, through
# Update.exe, and exits.
$launcherPath = (Resolve-Path $Launcher).Path
$program = Join-Path (Split-Path $launcherPath) "current\$(Split-Path -Leaf $launcherPath)"
$app = Open-App $launcherPath $program
Save-AppPicture $app $Picture
Write-Host "The app opened its window '$($app.MainWindowTitle)'."
Close-App $app
