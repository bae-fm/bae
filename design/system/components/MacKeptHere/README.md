# MacKeptHere

What the Sync settings of a library kept on this Mac show in place of the cloud home (`MacCloudHome`): how the library's other devices reach this Mac, and what stops them.

| Prop | |
| --- | --- |
| `network` | The networks devices reach this Mac on: Every network unless given, or one of them. |
| `addresses` | The address devices connect at, or a list of `{ text, after }`, one for each network. |
| `port` | 4610 unless given. |
| `external` | The address for devices away from home. With none, the row says to forward the port on the router first. |
| `externalInvalid` | What the person typed is no address, and the row shows two that are. |
| `problem` | Why devices cannot connect: `port-taken` and `network-gone` stand at their rows, and `failed` is a notice under the box, as is `firewall` on Windows. With `not-announced` and `local-network-off`, devices still connect at an address they know, and do not find this Mac by themselves; `local-network-off` is macOS refusing bae the local network. |
| `relay` | `off` or `on` adds the switch for bae's relay, with what the relay sees and keeps. With no `relay` there is no switch, as in the baeium edition. |
| `open`, `items`, `chosen`, `menuRight` | The network pop-up's menu, as `MacPopUpButton` takes them. |

**In the code:** macOS: `MacKeptHere` (`apps/bae-macos/bae/Modules/SettingsWindow/MacKeptHere.swift`), which `MacSettingsLibrary` shows on the Sync page through `MacKeptHereContainer`. It has no `relay` switch.
