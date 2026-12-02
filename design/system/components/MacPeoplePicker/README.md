# MacPeoplePicker

The artist field's dropdown, a `MacPickList` of people. Every person is a `MacLibraryRow`: picture, name, and a second line that is empty unless the search matched one of the person's other names, when it reads Also credited as and that name. A found or suggested person ends in ›, and clicking anywhere on the row picks the person; the dropdown never opens a person's page. A credit that adds a person carries a New chip after its name and has no picture. A credit with no catalog id adds a new person even when library people have its name; those people show under Suggested, and picking one credits them instead. There is no heading for the field's kind (Album artist) inside the dropdown.

| Prop | What it does |
|---|---|
| `credits` | The field's credits, comma separated, each a name with an optional chip after a colon (`Juno Vale:New`). Each ends in ✕. |
| `suggested` | Library people who share a New credit's name. A name ending in ! has no picture. |
| `query` | What the person typed; with it, the last row reads Add “…” as a new person. |
| `found` | The library people the search finds, each with the other name it matched after a colon (`Mara Quill:Mara Quil`). |

`MacAlbumArtistField` opens it through its `picker` prop, and the album artist under the title and each track's artist cell use that field.

**In the code:** macOS: `MacPeoplePicker` (`Views/Components/MetadataForm/MacPeoplePicker.swift`), opened by `MacAlbumArtistField`. Its shots are `mac.album.edit.artist*` (`baeShots/ShotScene+AlbumEditor.swift`).
