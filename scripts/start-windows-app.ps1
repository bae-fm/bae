# Start the Windows app through the launcher of a portable copy or an
# installation, wait for its window, save a picture of the window and close the
# app. Fails when the app exits or shows no window within a minute.
# Usage: start-windows-app.ps1 LAUNCHER PICTURE
param([Parameter(Mandatory)][string]$Launcher, [Parameter(Mandatory)][string]$Picture)
$ErrorActionPreference = 'Stop'

$userHome = New-Item -ItemType Directory -Path "$env:RUNNER_TEMP\bae-home"
foreach ($name in 'USERPROFILE', 'HOME', 'APPDATA', 'LOCALAPPDATA') {
    Set-Item "env:$name" $userHome.FullName
}
# The app finds no library of the runner's own tools.
$env:PATH = "$env:SystemRoot\System32;$env:SystemRoot"

# The launcher starts the program of the same name under current\, through
# Update.exe, and exits.
$launcherPath = (Resolve-Path $Launcher).Path
$name = [IO.Path]::GetFileNameWithoutExtension($launcherPath)
$programPath = Join-Path (Split-Path $launcherPath) "current\$name.exe"
Start-Process -FilePath $launcherPath
$deadline = (Get-Date).AddMinutes(1)
$app = $null
while (!$app -and (Get-Date) -lt $deadline) {
    Start-Sleep -Milliseconds 500
    $app = Get-Process -Name $name -ErrorAction SilentlyContinue | Where-Object Path -eq $programPath
}
if (!$app) { throw "The launcher started no $programPath in a minute." }
# The handle keeps the exit status readable.
$null = $app.Handle
while (!$app.HasExited -and $app.MainWindowHandle -eq 0 -and (Get-Date) -lt $deadline) {
    Start-Sleep -Milliseconds 500
    $app.Refresh()
}
if ($app.HasExited) { throw "The app exited with status $($app.ExitCode) before it showed a window." }
$shown = $app.MainWindowHandle -ne 0

# The window appears before its first frame.
Start-Sleep -Seconds 3
$app.Refresh()
if ($app.HasExited) { throw "The app exited with status $($app.ExitCode) after it showed a window." }
if (!$shown) {
    $app.Kill()
    throw 'The app showed no window in a minute.'
}

# The window draws itself into the picture: the arm64 runner's screen shows
# Windows' setup in front of it. 2 is PW_RENDERFULLCONTENT, which includes what
# the graphics card draws.
Add-Type -AssemblyName System.Drawing
Add-Type -Namespace Bae -Name Window -MemberDefinition @'
[StructLayout(LayoutKind.Sequential)]
public struct Rect { public int Left, Top, Right, Bottom; }
[DllImport("user32.dll", SetLastError = true)]
public static extern bool GetWindowRect(IntPtr window, out Rect rect);
[DllImport("user32.dll", SetLastError = true)]
public static extern bool PrintWindow(IntPtr window, IntPtr target, uint flags);
'@
$rect = [Bae.Window+Rect]::new()
if (![Bae.Window]::GetWindowRect($app.MainWindowHandle, [ref]$rect)) { throw 'The window gave no size.' }
$image = [System.Drawing.Bitmap]::new($rect.Right - $rect.Left, $rect.Bottom - $rect.Top)
$graphics = [System.Drawing.Graphics]::FromImage($image)
$target = $graphics.GetHdc()
$drawn = [Bae.Window]::PrintWindow($app.MainWindowHandle, $target, 2)
$graphics.ReleaseHdc($target)
if (!$drawn) { throw 'The window drew no picture.' }
$image.Save((Join-Path (Get-Location) $Picture))

Write-Host "The app opened its window '$($app.MainWindowTitle)'."
$null = $app.CloseMainWindow()
if (!$app.WaitForExit(20000)) {
    $app.Kill()
    throw 'The app did not quit when its window closed.'
}
