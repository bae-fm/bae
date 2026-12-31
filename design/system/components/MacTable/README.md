# MacTable

The Storage Manager's release table: the header, then one row a release, every other row on the hover fill and the selected row in the accent's tint.

| Prop | What it does |
| --- | --- |
| `columns` | The columns, `Title:width[:right][:up\|:down]` each, separated by commas. The first takes the room the others leave; `up` or `down` marks the column the table sorts by. |
| `rows` | The releases, one entry a row separated by semicolons, with one field a column in the columns' order, separated by `\|`: the title, the artist, the media, the storage (a `MacStorageChip` state, then its progress for a state that moves, such as `uploading 0.62`, or the computer's name for a state that names one, such as `on Ana’s Mac`), the files, the size and the date added. The Release column draws `MacReleaseCell`, and every other column `MacStorageCell`. |
| `selected` | The numbers of the selected rows, counting from 1 and separated by commas: the one the inspector shows, or several the person picked together. |
| `loading` | How many rows are still on their way after the given ones: each draws a placeholder bar in its Release column. |

The columns keep their widths: a table narrower than its columns, as beside the inspector, scrolls sideways. Each header is a button that sorts by its column. The date added reads `Oct 4, 2026`, in the platform's own date format.

`MacStorageWindow` says No releases over an empty table, and No matches while the filter's text finds nothing.

**In the code:** macOS: `MacTable` (`apps/bae-macos/bae/Modules/StorageManager/MacTable.swift`), AppKit's `NSTableView`, with one hosted cell a column.
