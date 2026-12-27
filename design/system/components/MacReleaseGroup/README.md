# MacReleaseGroup

A found album with its pressings, in a `MacPressingTable`: the album's `MacReleaseCard` (`title`, `artist`, and `cover`, the picture to draw when the title joins several releases' titles), then its pressings, the children (`MacPressingRow`s), and under them the Discogs data notice (`MacDiscogsDataNotice`) when one of them is from Discogs (`discogsNotice`), starting where the rows' text starts. Each album after the first starts a section's space below the one before it.

**In the code:** macOS: `MacReleaseGroup` (`apps/bae-macos/bae/Modules/ReleaseEditing/ReleaseGroupListView.swift`).
