# MacImportQueuedLine

The line an import's pane shows while the import waits in line behind others: a clock and "Queued to import", in secondary text, below the folder line. A running import draws its step and bar there instead (`MacProgress`). The row of the same import draws the clock alone (`MacImportRow`, `importQueued`).

**In the code:** macOS: the `Label` of `MacImportFolderImporting` (`apps/bae-macos/bae/Modules/ReleaseEditing/MacImportFolderImported.swift`) for the queued step.
