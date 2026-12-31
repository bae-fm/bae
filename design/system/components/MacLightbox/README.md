# MacLightbox

The lightbox: the shown picture on the backdrop in its own shape, as large as the stage between the Close button's row and the foot holds, the Close button, the Back and Forward buttons to the pictures before and after it, then at its foot the shown picture's name on one line (the strip's group label says where it came from) over the strip of every picture (`MacThumbnailStrip`). The top row has only Close, drawn with a thin X. A lone picture has no arrows and no strip, only its name. The pictures are `groups` (`Source:picture,picture;Other source:picture`, in the Change cover sheet's order: Your files, Embedded, Cover Art Archive, Discogs; a name with "booklet" or "liner" is a 2:1 spread), `selected` (the shown picture as `Source:name`), `cover` (the release's cover, drawn as artwork seeded by `album`), `unknown` (sources whose picture list this device has not stored) and `loading` (sources whose pictures are still downloading).

When the gallery has a Discogs picture, the caption keeps a line under the name for each picture, and Discogs' data notice is on it while the shown picture is from Discogs.

Clicking anywhere that is not the picture, a thumbnail, an arrow, the notice or Close closes the lightbox: the empty stage around the picture, the space around the caption and the strip, the gaps between groups. Double-clicking the picture zooms it to its own pixels about the point clicked, or to twice its fitted size when its own pixels are less than twice that; double-clicking while zoomed returns it to the fitted size.

Live Text reads the shown picture, and the person selects its words by dragging across them: `text` gives those words and `textBox` where they are.

`state`: `loading`, the progress ring beside Loading the image…, or `failed`, the centred notice Could not load the image with Retry; `details` adds Details for a failure with causes behind it, such as a zoom whose tiles core could not read. The folder's lightbox is one group named Images.

While loading, the ring fills as far as `share` (0 to 1) of the picture's file has been read, from the library's cloud or from a catalog, and turns without one, as for a file this computer has and for a folder's picture.

`person` names the person whose pictures the lightbox shows, which a click on the picture in their page's header opens: `groups` is then `Kept:1,2;Wikimedia Commons:1`, each picture's name its place in the group, and the caption says where the shown picture is from. `unknown` names the sources that haven't answered. `message` puts words over Done in the picture's place, with `detail` under them, and the state `waiting` a spinner while there is no picture yet. A person's picture doesn't zoom.

**In the code:** macOS: `MacLightbox` (`apps/bae-macos/bae/Modules/MacComponents/MacLightbox.swift`).
