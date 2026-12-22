# MacReleaseIdentity

The release's cover beside its identity, at the top of the import draft and the release editor's card.

- **Cover:** `cover`, or a plain tile when the release has none.
- **Album title** (`title`) and **album year** (`year`): `MacInlineField`s, the title large and the year quiet, each as wide as its value.
- **Album artist:** a `MacAlbumArtistField` (`artist`, with `artistChip`), in secondary text. A long list of artists is cut to the line's width with an ellipsis, its chip after it, and the year keeps its own line.
- **Children:** what the card puts under the year, in order: the folder's audio line and the `MacAlbumPicker`.

**In the code:** macOS: `MacReleaseIdentity` (`apps/bae-macos/bae/Modules/ReleaseEditing/MacReleaseIdentity.swift`), whose callers pass the audio line (`SourceAudioLine`) and the album row (`MacAlbumPicker`).
