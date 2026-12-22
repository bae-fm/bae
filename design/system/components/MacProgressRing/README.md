# MacProgressRing

A file's transfer ring in the Storage Manager's inspector: a ring that fills clockwise from the top as the file's upload or pin goes on.

- `value`: how far the transfer has got, from 0 to 1.
- The ring fills in the accent over a hairline, for an upload and a pin alike.
- `label` names the ring for VoiceOver. Without one, the row around the ring names it.

**In the code:** macOS: `MacProgressRing` (`apps/bae-macos/bae/Modules/StorageManager/MacProgressRing.swift`), which hosts `TransferRingNSView` (`apps/bae-macos/bae/Modules/StorageManager/TransferRingNSView.swift`); `StorageFileMark` (`apps/bae-macos/bae/Modules/StorageManager/MacFileRow.swift`) draws it for a moving file.
