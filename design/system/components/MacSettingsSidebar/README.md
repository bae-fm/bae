# MacSettingsSidebar

The Settings window's list of panes, on an inset panel. The window's traffic lights sit over its top; `MacSettingsWindow` draws them and the sidebar.

| Prop | |
| --- | --- |
| `pane` | The open pane, marked current. |
| `status`, `statusPane`, `statusTone` | A chip with the words `status` on the row of `statusPane`, in `statusTone` (warning unless given): Library's Offline. |
| `statusLabel` | The words a screen reader gets for the chip when `status` draws a symbol: Transfers’ Uploads paused. |
| `keptHere` | This Mac keeps the open library. Its albums neither upload nor download, so the list has no Transfers. |

**In the code:** macOS: `MacSettingsSidebar` (`apps/bae-macos/bae/Modules/SettingsWindow/MacSettingsSidebar.swift`), in `MacSettingsWindow`.
