# What the scripts that open the Windows app share (start-windows-app.ps1,
# upgrade-windows-app.ps1, open-windows-release-page.ps1), which dot-source this
# file: a home folder of the script's own, waits that fail with what they waited
# for, and opening, picturing, typing into and closing the app.

Add-Type -AssemblyName System.Drawing
Add-Type -Namespace Bae -Name Window -MemberDefinition @'
[StructLayout(LayoutKind.Sequential)]
public struct Rect { public int Left, Top, Right, Bottom; }
[DllImport("user32.dll", SetLastError = true)]
public static extern bool GetWindowRect(IntPtr window, out Rect rect);
[DllImport("user32.dll", SetLastError = true)]
public static extern bool PrintWindow(IntPtr window, IntPtr target, uint flags);
[DllImport("user32.dll", SetLastError = true)]
public static extern bool PostMessage(IntPtr window, uint message, IntPtr wParam, IntPtr lParam);
'@

# Give the app a new home folder of that name, and no developer tool on its path,
# so that it finds no library of the runner's own tools.
function Enter-AppHome([string]$Name) {
    $userHome = New-Item -ItemType Directory -Path "$env:RUNNER_TEMP\$Name"
    foreach ($variable in 'USERPROFILE', 'HOME', 'APPDATA', 'LOCALAPPDATA') {
        Set-Item "env:$variable" $userHome.FullName
    }
    $env:PATH = "$env:SystemRoot\System32;$env:SystemRoot"
}

# Run Done each second until it is true. Fails after the limit.
function Wait-For([int]$Seconds, [string]$What, [scriptblock]$Done) {
    $deadline = (Get-Date).AddSeconds($Seconds)
    while (!(& $Done)) {
        if ((Get-Date) -ge $deadline) { throw "Waited $Seconds s for $What." }
        Start-Sleep -Seconds 1
    }
}

# Open Opener, a launcher or a shortcut that starts Program, and wait for the
# app's window. Returns the app's process. Fails when the app exits or shows no
# window within a minute.
function Open-App([string]$Opener, [string]$Program) {
    Start-Process -FilePath $Opener
    $name = [IO.Path]::GetFileNameWithoutExtension($Program)
    $found = @{}
    Wait-For 60 "$Program to start" {
        $found.app = Get-Process -Name $name -ErrorAction SilentlyContinue | Where-Object Path -eq $Program
        $found.app
    }
    $app = $found.app
    # The handle keeps the exit status readable.
    $null = $app.Handle
    Wait-For 60 "the app's window" {
        $app.Refresh()
        if ($app.HasExited) { throw "The app exited with status $($app.ExitCode) before it showed a window." }
        $app.MainWindowHandle -ne 0
    }
    # The window appears before its first frame.
    Start-Sleep -Seconds 3
    $app.Refresh()
    if ($app.HasExited) { throw "The app exited with status $($app.ExitCode) after it showed a window." }
    $app
}

# The window takes a key as messages: another window may be in front of it.
function Send-AppMessage($App, [uint32]$Message, [int]$Value) {
    if (![Bae.Window]::PostMessage($App.MainWindowHandle, $Message, $Value, 1)) {
        throw 'The window took no key.'
    }
}

# Press and release a key, by its virtual key code, in the app's main window.
function Send-AppKey($App, [int]$Key) {
    Send-AppMessage $App 0x100 $Key
    Send-AppMessage $App 0x101 $Key
}

# The window draws itself into the picture: the arm64 runner's screen shows
# Windows' setup in front of it. 2 is PW_RENDERFULLCONTENT, which includes what
# the graphics card draws.
function Save-WindowPicture([IntPtr]$Window, [string]$Picture) {
    $rect = [Bae.Window+Rect]::new()
    if (![Bae.Window]::GetWindowRect($Window, [ref]$rect)) { throw 'The window gave no size.' }
    $image = [System.Drawing.Bitmap]::new($rect.Right - $rect.Left, $rect.Bottom - $rect.Top)
    $graphics = [System.Drawing.Graphics]::FromImage($image)
    $target = $graphics.GetHdc()
    $drawn = [Bae.Window]::PrintWindow($Window, $target, 2)
    $graphics.ReleaseHdc($target)
    if (!$drawn) { throw 'The window drew no picture.' }
    $image.Save([IO.Path]::GetFullPath($Picture, (Get-Location).Path))
}

function Save-AppPicture($App, [string]$Picture) {
    Save-WindowPicture $App.MainWindowHandle $Picture
}

# Ask the app's window to close, as a person does, and wait for the app to quit.
function Close-App($App) {
    $null = $App.CloseMainWindow()
    if (!$App.WaitForExit(20000)) {
        $App.Kill()
        throw 'The app did not quit when its window closed.'
    }
}
