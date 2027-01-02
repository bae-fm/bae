# MacKeptOn

What the Sync settings show in place of the cloud home (`MacCloudHome`) on the other devices of a library that a computer keeps: the computer's name over how this device reaches it. While the computer does not answer, the page leaves this section out: `MacSyncStatus` names the computer and says what to check.

| Prop | |
| --- | --- |
| `name` | The computer that keeps the library. |
| `via` | `local` (On your local network) or `internet` (Over the internet). |
| `bare` | The one row Kept on, for a box that holds other rows too: the welcome window's library details put it under the status. |

**In the code:** macOS: `MacKeptOn` (`apps/bae-macos/bae/Modules/SettingsWindow/MacKeptOn.swift`), which `MacSettingsLibrary` shows on the Sync page. It does not take `bare`.
