# MacPeoplePicker

The artist field's dropdown, a `MacPickList` of people. Every person is a `MacLibraryRow`: picture, name, and a second line that describes the person: Also known as and the other name when the search matched one of the person's other names, else what the person's catalog record says of them, and none when it says nothing. After the library people the search finds come the people MusicBrainz and Discogs find for the typed name that the library doesn't hold, drawn as the same rows with what the catalog says of them, with the placeholder for a picture and no mark of which catalog each came from. Until the catalogs answer, a loading row stands in their place, or, while a busy MusicBrainz keeps their search waiting, the line MusicBrainz is busy. Waiting… with its bar; a catalog bae cannot reach is named in one line there instead, and the rest of the dropdown works as before. When the read of the library's people or of the catalogs' answer fails, a quiet notice in their place says why, with Details, until the read answers again. A found or suggested person ends in ›, and clicking anywhere on the row picks the person; the dropdown never opens a person's page. A credit that adds a person carries a New chip after its name and has no picture. A credit with no catalog id adds a new person even when library people have its name; those people show under Suggested, and picking one credits them instead. There is no heading for the field's kind (Album artist) inside the dropdown.

| Prop | What it does |
|---|---|
| `credits` | The field's credits, comma separated, each a name with an optional chip after a colon (`Juno Vale:New`). Each ends in ✕. |
| `suggested` | Library people who share a New credit's name. A name ending in ! has no picture. |
| `query` | What the person typed; with it, the last row reads Add “…” as a new person. |
| `found` | The library people the search finds, separated by semicolons, each with the other name it matched after a colon (`Mara Quill:Mara Quil`) or what their catalog record says after a bar (`Mara Quill Quartet\|jazz quartet, NO`). |
| `catalog` | The people the catalogs find that the library doesn't hold, written as `found` is. Picking one credits a new person linked to that record. |
| `catalogs` | Where the catalogs' answer stands: `searching` draws the loading row; `busy` draws the line that says MusicBrainz is busy; `unreachable` draws the line naming the catalogs in `unreachable` (MusicBrainz and Discogs unless given); `failed` draws the notice saying why the read failed. |
| `focused` | The search field has the keyboard. The Windows and Linux app focuses it when the dropdown opens. |

`MacAlbumArtistField` opens it through its `picker` prop, and the album artist under the title and each track's artist cell use that field.

**In the code:** macOS: `MacPeoplePicker` (`apps/bae-macos/bae/Modules/ReleaseEditing/MacPeoplePicker.swift`), opened by `MacAlbumArtistField`. Its shots are `mac.album.edit.artist*` (`apps/bae-macos/bae/TestModules/baeShots/ShotScene+AlbumEditor.swift`).
