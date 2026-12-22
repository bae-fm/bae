# MacImportReleaseSummary

The release a folder holds, as the import pane shows it beside the folder's cover while bae imports it: the album title as a heading, the album artist under it, then the release lines, edition, copy and audio, in small tertiary text. The title and the artist each keep to one line and lose their end to "…" when they don't fit.

| Prop | What it does |
|---|---|
| `title` | The draft's album title. |
| `placeholder` | The draft has no title yet: the line says "Album title" in secondary text. |
| `artist` | The album artist; no line when the draft names none. |
| `edition` | The edition line of a catalog's release: its year, each label with its catalog numbers, then its country in the short form. Left out when the draft comes from the files' own tags. |
| `copy` | The copy line: the media and details, then the length. Left out when the draft comes from the files' own tags. |
| `audio` | The audio line: the audio the scan read, or the audio facts the files disagree on, written as VoiceOver speaks it, with plain spaces and hyphens. The line draws each fact with no-break spaces and hyphens, as the app does, and the line's `aria-label` is the plain words, which VoiceOver reads. |

**In the code:** macOS: `MacImportReleaseSummary` (`apps/bae-macos/bae/Modules/ReleaseEditing/MacImportReleaseSummary.swift`).
