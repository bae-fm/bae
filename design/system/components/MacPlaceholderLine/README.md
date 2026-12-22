# MacPlaceholderLine

A bar in `missing-art` where a line of text or a picture will be while it loads: the loading rows of a library list, the queue and the Storage Manager's table.

| Prop | |
| --- | --- |
| `width`, `height` | The bar's size in points. |
| `radius` | A picture's corners (a cover's 6pt); a bar has the bar radius otherwise. |
| `fixed` | Keeps its width in a row that shrinks its other parts. |

**In the code:** macOS: `MacPlaceholderLine` (`apps/bae-macos/bae/Modules/MacComponents/MacPlaceholderLine.swift`), in `MacQueuePlaceholderRow`, `MacLibraryRow` and the Storage Manager's `StorageListCell` (`apps/bae-macos/bae/Modules/StorageManager/StorageCells/StorageListCell.swift`).
