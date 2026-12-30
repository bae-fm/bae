# MacGripRow

A settings row that the person drags to another place in its box by the grip before its name, or moves with the up and down arrow keys while the grip has the keyboard. The box's order then means something: Import settings lists a catalog's sources in the order bae asks them.

| Prop | |
| --- | --- |
| `label` | The row's name. |
| `list` | What the rows are ordered in, such as the catalog. The grip is named “Move ”, the label, “, ” and the list, and a row's switch takes the label, “, ” and the list too, so two rows of one name in two boxes read apart. |
| `note` | The line under the name. |
| children | The row's controls. |

A dragged row's name and note follow the pointer in the platform's own drag, and a line in the accent marks where it would go (`MacQueueInsertLine`). A screen reader's Move up and Move down actions on the grip move the row too.

**In the code:** macOS: `MacGripRow` (`apps/bae-macos/bae/Modules/SettingsWindow/MacGripRow.swift`), in `MacSettingsImport`.
