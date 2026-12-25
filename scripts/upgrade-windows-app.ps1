# Check that an installed Windows app updates itself to the next signed release
# at quit and leaves the library intact, against a local server that answers as
# GitHub. With `refuse`, the server's feed has one changed byte, and the app
# stages nothing and keeps its version. With `reopen`, the shortcut opens the app
# again while the update installs, and that app stays open. `reopen` opens the
# library that `accept` made, so `accept` runs first.
#
# It runs on a runner that is thrown away, as its administrator: it installs the
# app for that account, adds the server's certificate to the machine's roots and,
# while it runs, names the local server github.com and api.github.com.
#
# Usage: upgrade-windows-app.ps1 accept|refuse|reopen SETUP RELEASE_FOLDER TAG PRIVATE_KEY PICTURE
# RELEASE_FOLDER has the next version's full package and feed, TAG is its tag
# and PRIVATE_KEY is the key whose public half the app has.
param(
    [Parameter(Mandatory)][ValidateSet('accept', 'refuse', 'reopen')][string]$Mode,
    [Parameter(Mandatory)][string]$Setup,
    [Parameter(Mandatory)][string]$ReleaseFolder,
    [Parameter(Mandatory)][string]$Tag,
    [Parameter(Mandatory)][string]$PrivateKey,
    [Parameter(Mandatory)][string]$Picture
)
$ErrorActionPreference = 'Stop'
. "$PSScriptRoot/windows-app.ps1"

# The shell scripts' bash: System32's bash starts WSL.
$bash = Join-Path (Split-Path (Split-Path (Get-Command git.exe).Source)) 'bin\bash.exe'
function Invoke-Script([string]$Name) {
    # Git Bash reads a path with forward slashes.
    $script = "$PSScriptRoot/$Name".Replace('\', '/')
    $paths = @($args | ForEach-Object { $_.Replace('\', '/') })
    & $bash $script @paths
    if ($LASTEXITCODE) { throw "$Name failed with status $LASTEXITCODE." }
}

# The edition's name starts Setup's file name, and the tag ends with the next
# version's number.
$edition = (Split-Path -Leaf $Setup).Split('-')[0]
$version = "0.$($Tag.Split('.')[-1]).0"
$package = Get-Item "$ReleaseFolder/*-full.nupkg"
$feed = Get-Item "$ReleaseFolder/releases.*.json"
$channel = $feed.Name -replace '^releases\.', '' -replace '\.json$', ''
$root = Join-Path $env:LOCALAPPDATA $edition
$program = Join-Path $root "current\$edition.exe"
$shortcut = Join-Path $env:APPDATA "Microsoft\Windows\Start Menu\Programs\$edition.lnk"
$updates = Join-Path $env:USERPROFILE ".$edition-updates"

function Get-InstalledVersion {
    ([xml](Get-Content -Raw "$root/current/sq.version")).package.metadata.version
}

# Windows lists the processes that have a file or folder open. A program whose
# working folder is the app's folder has that folder open.
Add-Type -Namespace Bae -Name Files -MemberDefinition @'
[DllImport("kernel32.dll", SetLastError = true, CharSet = CharSet.Unicode)]
static extern IntPtr CreateFileW(string name, uint access, uint share, IntPtr security,
    uint disposition, uint flags, IntPtr template);
[DllImport("kernel32.dll")]
static extern bool CloseHandle(IntPtr handle);
[DllImport("ntdll.dll")]
static extern int NtQueryInformationFile(IntPtr file, IntPtr[] status, IntPtr[] information,
    int length, int kind);

// The ids of the processes that have the path open, none when nothing is there.
public static long[] Users(string path) {
    // Read attributes alone, shared with each other use. The flag opens a folder.
    IntPtr file = CreateFileW(path, 0x80, 7, IntPtr.Zero, 3, 0x02000000, IntPtr.Zero);
    if (file == new IntPtr(-1)) {
        int error = Marshal.GetLastWin32Error();
        // No file or no folder of that name.
        if (error == 2 || error == 3) return new long[0];
        throw new System.ComponentModel.Win32Exception(error);
    }
    try {
        // FileProcessIdsUsingFileInformation: the count of ids, then each id.
        IntPtr[] information = new IntPtr[1024];
        int status = NtQueryInformationFile(file, new IntPtr[2], information,
            information.Length * IntPtr.Size, 47);
        if (status < 0) throw new Exception(String.Format("The query failed with 0x{0:X8}.", status));
        long[] ids = new long[(uint)information[0].ToInt64()];
        for (int i = 0; i < ids.Length; i++) ids[i] = information[i + 1].ToInt64();
        return ids;
    } finally {
        CloseHandle(file);
    }
}
'@

# One line for each process, other than this one, that has one of the paths open:
# its name, start, command line and those paths.
function Get-FileUsers([string[]]$Paths) {
    $users = @{}
    foreach ($path in $Paths) {
        try {
            foreach ($id in [Bae.Files]::Users($path)) {
                if ($id -ne $PID) { $users[$id] += @($path.Substring($root.Length + 1)) }
            }
        } catch [System.ComponentModel.Win32Exception] {
            # A file that is being deleted takes no new open.
            "  $path could not be asked about: $($_.Exception.Message)"
        }
    }
    foreach ($id in $users.Keys) {
        $process = Get-CimInstance Win32_Process -Filter "ProcessId = $id"
        $name = if ($process) {
            '{0}, started {1:HH:mm:ss.fff}, {2}' -f $process.Name, $process.CreationDate, $process.CommandLine
        } else { 'which has exited' }
        "  process $id ($name) has open: $($users[$id] -join ', ')"
    }
}

# The updater logs to Windows' event tracing, through the provider that its name,
# bae-bridge, gives the GUID of.
$work = (New-Item -ItemType Directory -Path "$env:RUNNER_TEMP\upgrade-$Mode").FullName
$session = "bae-upgrade-$Mode"
$provider = [System.Diagnostics.Tracing.EventSource]::new('bae-bridge').Guid
function Read-AppLog {
    logman update $session -fd -ets | Out-Null
    Copy-Item "$work/app.etl" "$work/read.etl"
    tracerpt "$work/read.etl" -o "$work/app.xml" -of XML -y | Out-Null
    if ($LASTEXITCODE) { throw "tracerpt failed with status $LASTEXITCODE." }
    Get-Content -Raw "$work/app.xml"
}

$release = (New-Item -ItemType Directory -Path "$work/release").FullName
Copy-Item $package, $feed $release
Invoke-Script sign-update-feed.sh $Tag $channel "$release/$($feed.Name)" (Resolve-Path $PrivateKey).Path
if ($Mode -eq 'refuse') {
    # The first byte of the feed, its opening brace, becomes a space.
    $bytes = [IO.File]::ReadAllBytes("$release/$($feed.Name)")
    $bytes[0] = 0x20
    [IO.File]::WriteAllBytes("$release/$($feed.Name)", $bytes)
}

# An authority of the test's own, which the machine trusts, signs the
# certificate of both names.
Invoke-Script make-test-github-certificate.sh $work
$authority = Import-Certificate -FilePath "$work/authority.pem" -CertStoreLocation Cert:/LocalMachine/Root
$hosts = "$env:SystemRoot\System32\drivers\etc\hosts"
$original = [IO.File]::ReadAllBytes($hosts)
$server = $null
# Which processes had the app's files open, each second of the update.
$record = [Collections.Generic.List[string]]::new()
try {
    Add-Content $hosts "`r`n127.0.0.1 github.com api.github.com"
    $server = Start-Process python -PassThru -NoNewWindow -RedirectStandardError "$work/server.log" -ArgumentList @(
        "`"$PSScriptRoot/serve-test-release.py`"", '--folder', "`"$release`"", '--tag', $Tag,
        '--certificate', "`"$work/server.pem`"", '--key', "`"$work/server.key`"")
    Wait-For 10 'the local server' {
        $client = [Net.Sockets.TcpClient]::new()
        try { $client.Connect('127.0.0.1', 443); $true } catch { $false } finally { $client.Dispose() }
    }
    logman start $session -p "{$provider}" 0xffffffffffffffff 0xff -o "$work/app.etl" -ets | Out-Null
    if ($LASTEXITCODE) { throw "logman failed with status $LASTEXITCODE." }

    $setup = Start-Process -FilePath (Resolve-Path $Setup) -ArgumentList '--silent' -Wait -PassThru
    if ($setup.ExitCode) { throw "Setup failed with status $($setup.ExitCode)." }
    if (!(Test-Path $shortcut)) { throw "Setup made no shortcut at $shortcut." }
    $installed = Get-InstalledVersion
    if ($installed -eq $version) { throw "Setup installed $version, the next release's version." }
    # A version that an earlier run of this test staged would hide that this one
    # stages nothing.
    if (Test-Path $updates) { Remove-Item -Recurse -Force $updates }

    # The updater's storage has one folder for each installation, and in it a
    # folder for each package it staged.
    function Get-StagedFolder {
        Get-ChildItem -Directory "$updates/*/*" -ErrorAction SilentlyContinue
    }

    $app = Open-App $shortcut $program
    if ($Mode -eq 'refuse') {
        Wait-For 60 'the app to refuse the feed' { (Read-AppLog).Contains('The update feed signature is invalid') }
        Save-AppPicture $app $Picture
        Close-App $app
        if (Get-StagedFolder | Where-Object Name -like 'package-*') { throw 'The app staged a package.' }
        if ((Get-InstalledVersion) -ne $installed) { throw 'The installed version changed.' }
    } else {
        # The keys of the welcome screen: Return on it starts a new library, and
        # Return on the name makes it. A key sent before the screen takes keys
        # is lost, so the keys are sent again until the library's database exists.
        # `reopen` makes none: the app opens the library that `accept` made.
        $stores = @{}
        Wait-For 60 'the library' {
            $stores.found = Get-Item "$env:USERPROFILE/.bae/stores/*/store.db" -ErrorAction SilentlyContinue
            if (!$stores.found -and $Mode -eq 'accept') {
                Send-AppKey $app 0x0D
                Start-Sleep -Seconds 2
                foreach ($character in 'Upgrade test'.ToCharArray()) { Send-AppMessage $app 0x102 ([int]$character) }
                Send-AppKey $app 0x0D
            }
            $stores.found
        }
        $store = @($stores.found)[0].FullName
        # The database file appears while the app is still making the library, so
        # the test goes on once the app logs that it has opened the library.
        Wait-For 60 'the open library' { (Read-AppLog).Contains('Application bootstrap completed') }

        # The package is staged when the updater's storage has its folder and no
        # other.
        $next = (Get-FileHash $package).Hash
        Wait-For 120 'the staged package' {
            $folders = @(Get-StagedFolder)
            if ($folders.Count -ne 1 -or $folders[0].Name -notlike 'package-*') { return $false }
            $staged = Join-Path $folders[0].FullName $package.Name
            (Test-Path $staged) -and (Get-FileHash $staged).Hash -eq $next
        }
        # Update.exe moves the app's folder as the app quits and gives up after
        # 10 s. The runner's own agent, provjobd, may read the program of a
        # running app and keep it open for longer: a read starts within about
        # 10 s of the app, takes up to 14 s and can stop for a moment. Nothing
        # says whether a read will come, so the app quits once it has run for
        # 20 s and no program has had its file open for 2 s.
        $read = @{ last = [datetime]::MinValue }
        $started = $app.StartTime
        Wait-For 120 "the runner to close $program" {
            try {
                # An open that shares nothing fails while another program has the file open.
                [IO.File]::Open($program, 'Open', 'Read', 'None').Dispose()
            } catch [IO.IOException] {
                $read.last = Get-Date
            }
            $now = Get-Date
            ($now - $started).TotalSeconds -ge 20 -and ($now - $read.last).TotalSeconds -ge 2
        }
        function Test-Installing {
            Get-Process -Name Update -ErrorAction SilentlyContinue | Where-Object Path -eq "$root\Update.exe"
        }
        if ($Mode -eq 'accept') {
            # Update.exe cannot move the app's folder while a program has it or
            # a file in it open.
            $paths = @("$root\current") +
                @(Get-ChildItem -Recurse -Force "$root\current" | ForEach-Object FullName)
            Close-App $app
            # Update.exe runs the installed program once before it exits.
            Wait-For 60 "the update to $version to install" {
                $record.Add("$(Get-Date -Format 'HH:mm:ss.fff'):")
                foreach ($line in Get-FileUsers $paths) { $record.Add($line) }
                !(Test-Installing) -and (Test-Path "$root/current/sq.version") -and
                    (Get-InstalledVersion) -eq $version
            }
            # The installed program has the older version stamped, so its updater
            # logs a configuration error at launch.
            $app = Open-App $shortcut $program
        } else {
            Close-App $app
            # Open-App fails when the first process ends, as a launch during an
            # install does.
            Start-Process -FilePath $shortcut
            $reopened = @{}
            Wait-For 90 'the app to open after the install' {
                if (Test-Installing) { return $false }
                $reopened.app = Get-Process -Name $edition -ErrorAction SilentlyContinue |
                    Where-Object { $_.Path -eq $program -and $_.MainWindowHandle -ne 0 }
                $reopened.app
            }
            $app = $reopened.app
            # The window appears before its first frame.
            Start-Sleep -Seconds 3
            $app.Refresh()
            if ($app.HasExited) { throw 'The reopened app exited after it showed a window.' }
            # The runner's own agent can block the install, so the version that
            # opens is not checked.
            Write-Host "The installed version is $(Get-InstalledVersion)."
            if (!(Read-AppLog).Contains('An update installs, so bae opens once it has ended')) {
                Write-Host '::warning::The installer had ended before bae opened again, so this run did not test a launch during an install.'
            }
        }
        Save-AppPicture $app $Picture
        Close-App $app
        if (!(Test-Path $store)) { throw "The library's database is gone." }
        python "$PSScriptRoot/check-library-integrity.py" $store
        if ($LASTEXITCODE) { throw "The library's database failed its integrity check." }
    }

    Start-Process -FilePath "$root\Update.exe" -ArgumentList 'uninstall', '--silent' -Wait
    # Update.exe deletes itself and its folder after it exits.
    Wait-For 60 "the uninstaller to delete $root" { !(Test-Path $root) }
    if (Test-Path $shortcut) { throw "The uninstaller left the shortcut $shortcut." }
    if ($Mode -ne 'refuse' -and !(Test-Path $store)) { throw "Uninstalling deleted the library's database." }
} catch {
    # A failed run shows what the app, Update.exe and the server logged.
    if (Test-Path "$work/app.etl") { Read-AppLog | Write-Host }
    $updaterLog = "$env:LOCALAPPDATA\velopack\velopack_$edition.log"
    if (Test-Path $updaterLog) { Get-Content $updaterLog | Write-Host }
    Get-Process -Name Update, $edition -ErrorAction SilentlyContinue |
        Format-Table Id, Path, StartTime | Out-String | Write-Host
    if ($record.Count) {
        Write-Host "The processes that had the app's files open after it closed, each second:"
        $record | Write-Host
    }
    Write-Host "The installed version is $(if (Test-Path "$root/current/sq.version") { Get-InstalledVersion })."
    if (Test-Path "$work/server.log") { Get-Content "$work/server.log" | Write-Host }
    throw
} finally {
    logman stop $session -ets | Out-Null
    if ($server) { Stop-Process -Id $server.Id -ErrorAction SilentlyContinue }
    [IO.File]::WriteAllBytes($hosts, $original)
    Get-ChildItem Cert:/LocalMachine/Root | Where-Object Thumbprint -eq $authority.Thumbprint | Remove-Item
}
Write-Host "$edition passed the $Mode test of the update to $version."
