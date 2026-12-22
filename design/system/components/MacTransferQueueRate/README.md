# MacTransferQueueRate

One transfer queue under the Storage Manager's list (`MacStorageFooter`), in secondary text: its arrow, an image named for its queue (Uploads, Downloads, Exports), its rate or what holds the whole queue back, and the Pause button, or Resume while the person has paused it.

| Prop | |
| --- | --- |
| `kind` | `uploads`, `pins` or `exports`. |
| `rate` | How fast the queue goes: 2.4 MB/s. Exports count how far they have got instead, as a percent: 42%. |
| `wait` | What holds the queue back, in place of the rate: Paused, Waiting for network, Waiting for Wi-Fi, Retrying at 6:40 PM. Paused turns Pause into Resume. |

**In the code:** macOS: `MacTransferQueueRate` (`apps/bae-macos/bae/Modules/StorageManager/MacTransferQueueRate.swift`), with `QueuePauseButton` (`apps/bae-macos/bae/Modules/StorageManager/QueuePauseButton.swift`).
