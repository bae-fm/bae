# Pack a folder of the Windows app (//apps/bae-gpui/release:<edition>_release_prod)
# with Velopack's vpk: Setup and the portable zip, named
# <edition>-windows-<cpu>-setup.exe and -portable.zip, and the full package and
# feed through which an installed copy updates itself, under vpk's names, since
# the feed names the package. vpk signs the programs and DLLs with no trusted
# signature, its launcher, Update.exe and Setup with the certificate of
# THUMBPRINT in the account's store.
# Usage: pack-windows-app.ps1 -Edition bae|baeium -Cpu x64|arm64 -Version 0.N
#        -Folder FOLDER -Icon ICO -Thumbprint THUMBPRINT -Output OUTPUT_DIR
param(
    [Parameter(Mandatory)][ValidateSet('bae', 'baeium')][string]$Edition,
    [Parameter(Mandatory)][ValidateSet('x64', 'arm64')][string]$Cpu,
    [Parameter(Mandatory)][string]$Version,
    [Parameter(Mandatory)][string]$Folder,
    [Parameter(Mandatory)][string]$Icon,
    [Parameter(Mandatory)][string]$Thumbprint,
    [Parameter(Mandatory)][string]$Output
)
$ErrorActionPreference = 'Stop'

# The app's updater reads the feed of this channel (apps/bae-gpui/src/updates/release.rs).
$channel = if ($Edition -eq 'bae') { 'win' } else { "win-$Edition" }
if ($Cpu -eq 'arm64') { $channel += '-arm64' }

# The ID that the installed app's shortcuts and process have: Edition::app_id
# (apps/bae-gpui/src/instance.rs).
$appId = if ($Edition -eq 'bae') { 'fm.bae.desktop-gpui' } else { 'fm.bae.desktop-gpui.baeium' }

$work = New-Item -ItemType Directory -Path (Join-Path $env:RUNNER_TEMP "pack-$([guid]::NewGuid())")
vpk --yes --skip-updates pack --packId $Edition --packVersion "$Version.0" --packDir $Folder `
    --runtime "win-$Cpu" --channel $channel --mainExe "$Edition.exe" --icon $Icon --delta None `
    --shortcuts StartMenuRoot --aumid $appId --outputDir $work.FullName `
    --signParams "/sha1 $Thumbprint /fd sha256 /tr http://timestamp.digicert.com /td sha256"
if ($LASTEXITCODE) { exit $LASTEXITCODE }

$null = New-Item -ItemType Directory -Force -Path $Output
Move-Item "$work\$Edition-$channel-Setup.exe" "$Output\$Edition-windows-$Cpu-setup.exe"
Move-Item "$work\$Edition-$channel-Portable.zip" "$Output\$Edition-windows-$Cpu-portable.zip"
Move-Item "$work\*-full.nupkg" $Output
Move-Item "$work\releases.$channel.json" $Output
Remove-Item -Recurse -Force $work
