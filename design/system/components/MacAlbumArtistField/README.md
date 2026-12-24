# MacAlbumArtistField

An artist field: a button that opens the artist picker, drawn as its value until the pointer is over it or it has focus, when it shows the field's box, as a `MacInlineField` does.

| Prop | What it does |
|---|---|
| `artist` | The artists the field names. |
| `chip` | New for an artist the import adds, or a count of the new ones (1 new), in the accent. A field whose artists are all in the library has none. |
| `picker` | The field open: the people picker hangs from the middle of its bottom (see `MacPeoplePicker` for the JSON object it takes). The field then names the picker's credits and counts the ones that carry New. |
| `placeholder` | Shown in the tertiary colour while the field names no one: Album artist unless given (a track row's says Artist). |
| `inherited` | A track that takes the album's artists: Album artist in the tertiary colour. |
| `secondary` | The artists in secondary text, as the album identity draws them. |
| `column` | Fills its column, as a track row's artist does; otherwise the field is as wide as its value. |
| `off` | Turned off: the field shows its artists and opens no picker. |

**In the code:** macOS: `MacAlbumArtistField` (`apps/bae-macos/bae/Modules/ReleaseEditing/MacAlbumArtistField.swift`), in `MacReleaseIdentity` and `ReleaseMetadataTrackRow`. It opens `MacPeoplePicker`.
