# MacPickList

A dropdown for picking several things and adding new ones, for any list: the picked things as rows that end in ✕, a Suggested label over rows the person may pick instead, a Search label over the search field, what the search found, a line saying what the search could not ask, and an Add row last. Each section appears only when it has rows (Suggested) or words (the Add row). Rows are `MacLibraryRow`s. The dropdown is a `MacPopover` that hangs from the middle of the bottom of what opens it; its padding above the first row equals its padding under the last line. The labels, the note and the Add row start where the rows' pictures start, and the Add row is drawn as the release fields' + Add is.

| Prop | What it does |
|---|---|
| `picked` | The rows of what is picked, each ending in ✕. |
| `suggested`, `suggestedLabel` | Rows the person may pick instead, under the label (Suggested unless given). |
| `searchLabel`, `placeholder`, `query`, `fieldLabel` | The label over the search field (Search unless given), the field's placeholder and text, and the name VoiceOver reads for it. |
| `found` | The rows the search found, each ending in ›. |
| `note` | One line in secondary text after the found rows, where more of them would be: what the search could not ask. |
| `add` | The Add row's words; it is the last row, and absent without them. |
| `focused` | The search field has the keyboard. |

**In the code:** macOS: `MacPickList` (`apps/bae-macos/bae/Modules/MacComponents/MacPickList.swift`), which `MacPeoplePicker` fills with its rows. Its shots are the artist picker's, `mac.album.edit.artist*` (`apps/bae-macos/bae/TestModules/baeShots/ShotScene+AlbumEditor.swift`).
