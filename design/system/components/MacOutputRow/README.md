# MacOutputRow

An export or save in the Storage Manager's inspector, built on `MacItem`: the export mark, the release's title, its files and size (with the save's preset), and what the entry waits to do or does in secondary text (Queued to export, Queued to save, Exporting or Saving, with the running one's percent); when it was queued and the cancel mark. A failed one has no state line: under it the notice Export failed, Cancel it, then try again., with Details, which opens the error in an alert, and Cancel this export.

**In the code:** macOS: `MacOutputRow` (`apps/bae-macos/bae/Modules/StorageManager/MacOutputRow.swift`), placed by `StorageTransferControls`.
