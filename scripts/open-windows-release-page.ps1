# Check that a portable copy of the Windows app opens the Windows releases' page
# for *Check for updates…* in the bae menu and names the download, and that the
# copy's files stay as they were.
#
# Windows opens the page. A stand-in for the browser records the address. It runs
# on a runner that is thrown away: it makes the stand-in the program that the
# runner's account opens https addresses with.
#
# Usage: open-windows-release-page.ps1 PORTABLE_ZIP PICTURE
param([Parameter(Mandatory)][string]$PortableZip, [Parameter(Mandatory)][string]$Picture)
$ErrorActionPreference = 'Stop'
. "$PSScriptRoot/windows-app.ps1"
Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes
Add-Type -Namespace Bae -Name Association -MemberDefinition @'
[DllImport("shlwapi.dll", CharSet = CharSet.Unicode)]
public static extern int AssocQueryString(int flags, int kind, string association, string verb, char[] value, ref int length);
'@

# A window's words as a screen reader reads them: the name and the description of
# each part. The system's UI Automation has the description, which .NET's
# wrapper of it lacks, so this declares as much of its interfaces as that takes.
Add-Type -TypeDefinition @'
using System;
using System.Collections.Generic;
using System.Runtime.InteropServices;

namespace Bae {
    [ComImport, Guid("30cbe57d-d9d0-452a-ab13-7ac5ac4825ee"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
    interface IAutomation {
        void Slot1(); void Slot2(); void Slot3();
        IElement ElementFromHandle(IntPtr window);
        void Slot5(); void Slot6(); void Slot7(); void Slot8(); void Slot9(); void Slot10(); void Slot11();
        void Slot12(); void Slot13(); void Slot14(); void Slot15(); void Slot16(); void Slot17(); void Slot18();
        [return: MarshalAs(UnmanagedType.IUnknown)] object CreateTrueCondition();
    }

    [ComImport, Guid("d22108aa-8ac5-49a5-837b-37bbb3d7591e"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
    interface IElement {
        void Slot1(); void Slot2(); void Slot3();
        IElements FindAll(int scope, [MarshalAs(UnmanagedType.IUnknown)] object condition);
        void Slot5(); void Slot6(); void Slot7();
        object GetCurrentPropertyValue(int property);
    }

    [ComImport, Guid("14314595-b4bc-4055-95f2-58f2e42c9855"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
    interface IElements {
        int Length { get; }
        IElement GetElement(int index);
    }

    public static class Screen {
        public static string[] Words(IntPtr window) {
            var automation = (IAutomation)Activator.CreateInstance(
                Type.GetTypeFromCLSID(new Guid("ff48dba4-60ef-4201-aa87-54103eef594e")));
            var words = new List<string>();
            // 7 is the element and all under it.
            var parts = automation.ElementFromHandle(window).FindAll(7, automation.CreateTrueCondition());
            for (var index = 0; index < parts.Length; index++) {
                var part = parts.GetElement(index);
                // The name and the full description.
                foreach (var property in new[] { 30005, 30159 }) {
                    try {
                        var value = part.GetCurrentPropertyValue(property) as string;
                        if (!string.IsNullOrEmpty(value)) words.Add(value);
                    } catch (COMException error) when (error.HResult == unchecked((int)0x80040201)) {
                        // The part left the window after it was found.
                    }
                }
            }
            return words.ToArray();
        }
    }
}
'@

# The words that the app's windows show, each with its window.
function Get-AppWords($App) {
    $automation = [System.Windows.Automation.AutomationElement]
    $ofApp = [System.Windows.Automation.PropertyCondition]::new($automation::ProcessIdProperty, $App.Id)
    foreach ($window in $automation::RootElement.FindAll('Children', $ofApp)) {
        $handle = [IntPtr]$window.Current.NativeWindowHandle
        foreach ($words in [Bae.Screen]::Words($handle)) {
            [pscustomobject]@{ Window = $handle; Words = $words }
        }
    }
}

function Test-AppShows($App, [string[]]$Texts) {
    $shown = @(Get-AppWords $App).Words
    !($Texts | Where-Object { $shown -cnotcontains $_ })
}

# What Windows knows about how it opens https addresses: 1 is the command, and 20
# the registry's class that has it.
function Get-HttpsAssociation([int]$Kind) {
    $value = [char[]]::new(2048)
    $length = $value.Length
    # 0x1000 is ASSOCF_IS_PROTOCOL.
    $result = [Bae.Association]::AssocQueryString(0x1000, $Kind, 'https', 'open', $value, [ref]$length)
    if ($result) { throw "Windows names no program for https addresses (0x$($result.ToString('X8')))." }
    [string]::new($value, 0, $length - 1)
}

# The portable zip's name is the edition, the system and the CPU.
$edition, $null, $cpu, $null = (Split-Path -Leaf $PortableZip).Split('-')
$work = (New-Item -ItemType Directory -Path "$env:RUNNER_TEMP\release-page").FullName
$copy = "$work\copy"
Expand-Archive $PortableZip -DestinationPath $copy
function Get-CopyFiles {
    Get-ChildItem -Recurse -File -Force $copy |
        ForEach-Object { "$((Get-FileHash -LiteralPath $_.FullName).Hash) $($_.FullName.Substring($copy.Length + 1))" }
}
$before = @(Get-CopyFiles)

$opened = "$work\opened"
Set-Content "$work\browser.ps1" "param([string]`$Address) Add-Content -LiteralPath '$opened' `$Address"
$browser = "`"$((Get-Process -Id $PID).Path)`" -NoProfile -File `"$work\browser.ps1`" `"%1`""
# The account's own classes come before the machine's, whichever program the
# machine or the account chose.
$key = "HKCU:\Software\Classes\$(Get-HttpsAssociation 20)\shell\open\command"
New-Item -Path $key -Force | Out-Null
Set-ItemProperty -Path $key -Name '(default)' -Value $browser
Set-ItemProperty -Path $key -Name DelegateExecute -Value ''
if ((Get-HttpsAssociation 1) -ne $browser) {
    throw "Windows opens https addresses with $(Get-HttpsAssociation 1), not the stand-in."
}

Enter-AppHome 'bae-release-page-home'
$page = 'https://github.com/bae-fm/bae/releases?q=windows-v'
$app = Open-App "$copy\$edition.exe" "$copy\current\$edition.exe"
try {
    Wait-For 60 'the welcome screen' { Test-AppShows $app 'Create new library…' }
    # F10 opens the bae menu with its first line, Check for updates…, under the
    # keys. A key sent before the screen takes keys is lost, so it is sent again
    # until the menu shows.
    Wait-For 60 'the bae menu' {
        $shown = Test-AppShows $app 'Check for updates…'
        if (!$shown) { Send-AppKey $app 0x79 }
        $shown
    }
    Send-AppKey $app 0x0D
    Wait-For 30 "Windows to open $page" { (Test-Path $opened) -and (Get-Content -Raw $opened).Trim() -ceq $page }
    $heading = 'Download the new version'
    Wait-For 30 'the notice to name the download' {
        Test-AppShows $app $heading, "Choose the $edition download for Windows, $cpu."
    }
    # The notice is a window of its own.
    Save-WindowPicture (Get-AppWords $app | Where-Object Words -ceq $heading)[0].Window $Picture
    Close-App $app
} catch {
    # A failed run shows what the app showed and what Windows opened.
    Write-Host "The app showed: $(@(Get-AppWords $app).Words | Join-String -Separator ' | ')"
    if (Test-Path $opened) { Write-Host "Windows opened: $(Get-Content -Raw $opened)" }
    throw
}

$changed = @(Compare-Object $before @(Get-CopyFiles))
if ($changed) {
    $changed | ForEach-Object { Write-Host "$($_.SideIndicator) $($_.InputObject)" }
    throw "The app changed its portable copy."
}
Write-Host "$edition-windows-$cpu opened the release page"
