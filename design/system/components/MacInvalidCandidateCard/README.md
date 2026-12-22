# MacInvalidCandidateCard

The skipped-folder component shows a warning where a release's Import button would appear. The warning says “Folder skipped” and gives the reason (`reason`) and the repair step (`advice`) in two sentences. The component shows the cover (`cover`) beside the release title and artist (`title` and `artist`), or shows the folder's name (`folder`) when the tags give no title.

To match the Skipped board, show “Folder skipped” and add the repair sentence for the reason listed in the spec. [MacInvalidCandidateCard.swift, line 23](../../../../apps/bae-macos/bae/Modules/ReleaseEditing/MacInvalidCandidateCard.swift#L23) passes the full reason as the title and supplies no advice.
