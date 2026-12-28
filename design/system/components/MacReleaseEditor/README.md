# MacReleaseEditor

The one editor of a release, in the import pane (a found folder's draft or an imported folder) and in the album's Edit release sheet. The two differ only in the action row, `actions`.

- **`import`:** where the import goes (`to`: This Mac or Cloud, shown when the library has cloud storage, `cloud`) and Import, or Retry import (`retry`). A folder with nothing to import (`blank`) shows neither. The folder's `check` sits in a warning `MacNotice` under that row. When a picked catalog release has no track for some of the folder's audio, the import leaves those files out, and a second warning `MacNotice` under the row names each one (`leftOut`). Its title is Audio left out, its line says how to import the files, and Pick another release… opens Search.
- **`save`:** Cancel once something changed (`changed`), and Save.

When a save reads an audio file, `reading` shows a spinner and the filename before Cancel and Save. The editor disables both buttons, the cover, Unlink, the Metadata menu and the album pop-up until the read ends. The identity, the fields with their steppers, the track table and the Files list stay disabled too. Each button and field the read disables dims to the off opacity; the cover, a picture, keeps its look.

While a `save` editor reads a release picked on Find online before it applies it, `applying` shows the line that names the read, with a moving bar, under the action row, and the editor is off as while it reads a file. While MusicBrainz turns everyone away, the line says MusicBrainz is busy.

While a save waits for MusicBrainz, which turns everyone away as it looks up the people the save adds, `saveWaiting` shows the line that says so under the action row, with a moving bar. The editor is off as while it reads a file, but Cancel is on: it stops the save, which writes nothing, and the editor keeps the changes.

Everything else is the same in both:

- **Identify:** Automatic, Search and the ⋯ button that opens the Metadata menu (apply the files' tags, clear the metadata), in a `MacIdentifyBar`.
- **Card:** the cover (`cover`, or a plain tile) and a `MacReleaseIdentity`: the album title (`title`), the album artist (`artist`, with `artistChip`), the album's year (`year`), the audio line (`audio`: `FLAC · 44.1 kHz · 16-bit · Stereo`) and a `MacAlbumPicker` (`album`, with `albumInLibrary`, `albumPicked` and `albumOpen`). Then a `MacReleaseFields`: Year (`pressingYear`), Media (`media`), Label (`labels`), Country (`country`, with `countryOpen`), Barcode (`barcodes`), Status (`status`), Packaging (`packaging`) and Details (`details`). The card ends with a `MacRecordLinks` (`records`) and Unlink, which drops the link and its records, and under them a `MacDiscogsDataNotice` when the release shows values or a cover from Discogs (`discogsNotice`). With no records, as after Unlink, the notice alone ends the card.
- **Gallery:** `images`, a `MacImportImages`, above the tracks.
- **Track table:** the children, in a `MacImportTable`: side headings, `MacImportSheetCaption` rows for CUE sheets and `MacImportTrackRow` rows.
- **Files:** `files`, a `MacReleaseFiles`, under the tracks.

A part with no value draws nothing: no audio line without `audio`, no album picker without `album`, no records line without `records`, no gallery without `images`, no table without children, no Files list without `files`.

A skipped folder's pane is read-only and uses `MacInvalidCandidateCard`.

**In the code:** macOS: `MacReleaseEditor` (`apps/bae-macos/bae/Modules/ReleaseEditing/MacReleaseEditor.swift`), whose `actionRow` is `importing` in the import pane (`MacImportFolder`) and `saving` in the Edit release sheet and an imported folder's pane (`ReleaseEditorView`).
