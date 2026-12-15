# AndroidSourceField

One field of a person's editor on Android: its label with the pop-up that names the source of its value at the end, then the value as text the person can't type into. Opening the pop-up (`menu`) asks every linked source for its value as it is now: `loading` shows each source with a spinner until it answers, `loaded` shows each source's value (`sources`, `Wikipedia:value|Discogs:value`) with the one the value came from checked (`source`), a source with nothing for the field dimmed (`none`, such as No bio); `offline` says bae can't reach the sources (`offline`) and the field stays as it is. Picking a source fills the field with its value. There is no Edited choice.

**In the code:** `AndroidSourceField` in `apps/bae-android/app/src/main/java/fm/bae/app/ui/library/PersonEditParts.kt`.
