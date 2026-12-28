# MacTransferLine

One transfer in the Activity panel (`MacActivity`): what it does, how far it has got, then a bar.

| Prop | |
| --- | --- |
| `label` | What the transfer does: Syncing changes, Uploading, Pinning, Moving to This Mac, Downloading metadata. The words also name the bar. |
| `count` | How far it has got, in releases done of the batch ("1 of 3 releases"), or for Downloading metadata in people ("3 of 12 people"), or what the line waits for in its place (Paused, Waiting for network). |
| `progress` | How much of the batch's bytes bae has moved, 0 to 1, or for Downloading metadata the share of its people done. Without it the bar moves, as syncing draws it, since syncing counts nothing. |
| `pausable`, `paused` | The line ends in Pause, or Resume while `paused`. Pinning and moving to This Mac are one queue, so both lines' buttons pause it. |

**In the code:** macOS: `MacTransferLine` (`apps/bae-macos/bae/Modules/bae/MacTransferLine.swift`).
