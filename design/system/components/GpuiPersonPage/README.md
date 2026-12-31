# GpuiPersonPage

The page shows a person’s picture, names, bio and credits. The sidebar offers links and actions. The round picture is a button that opens the person’s pictures (`GpuiLightbox`), also when it is empty (`noImage`) and the person links a record (`opensPictures`).

When the bio or the picture is from Discogs, `discogsNotice` draws `GpuiDiscogsDataNotice` after the bio, and a bio from Discogs has no `source`. Members and Member of end with `GpuiDiscogsDataNotice` when Discogs named a membership they show.

**In the code:** Windows and Linux: `GpuiPersonPage` in `apps/bae-gpui/library-browse`.
