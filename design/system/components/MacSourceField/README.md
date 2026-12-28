# MacSourceField

One field of a person's editor: its label, its value as text the person can't type into, and a pop-up beside it that names the source the value came from. Opening the pop-up asks every linked source for its value as it is now. `menu`: `loading` shows each source with a spinner until it answers, `busy` shows them so with a line saying that MusicBrainz is busy while it turns everyone away, `loaded` shows each source's value (`sources`) with the one the value came from checked (`source`), and a source with nothing for the field is dimmed and says so (`none`, such as No bio); `offline` says bae can't reach the sources (`offline`) and the field stays as it is. Picking a source fills the field with its value. There is no Edited choice and no note that a source has changed.

**In the code:** macOS: `MacSourceField` (`apps/bae-macos/bae/Modules/LibraryBrowse/MacSourceField.swift`), with its pop-up menu (`MacSourceFieldMenu`, in the same file), in `MacLibraryPersonEdit`.
