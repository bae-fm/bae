# MacTransferSummary

A release's upload, pin or move to This Mac in the inspector: the counts (the first bold in the accent while its files move, the last of several muted) with Cancel, then bytes, rate and a bar. `kind` is `upload` (the default), `pin` or `moveToThisDevice`. `waiting` draws the first count plain, for a transfer that waits its turn.

**In the code:** macOS: `MacTransferSummary` (`apps/bae-macos/bae/Modules/StorageManager/MacTransferSummary.swift`), one view for each kind, with `StorageTransferCounts` (`apps/bae-macos/bae/Modules/StorageManager/`).
