# IosLightbox

A release's pictures full screen on black: Close at the top end, the shown picture in its own shape fitted to the width, and at the foot its name over the strip of every picture (`IosThumbnailStrip`). The person swipes between pictures or taps a thumbnail; there is no page counter, since the strip shows the place. Tapping anywhere that is not the picture, a thumbnail or Close closes it, and so does swiping down. Double-tapping the picture zooms it to its own pixels about the point tapped, or to twice its fitted size when its own pixels are less than twice that; double-tapping while zoomed returns it to the fitted size. A lone picture has no strip. The pictures are `groups` (`Source:picture,picture;Other source:picture`, in the order Your files, Embedded; a name with "booklet" is a 2:1 spread), `selected` (the shown picture as `Source:name`) and `cover` (the release's cover, drawn as artwork seeded by `album`). A phone downloads no catalog's pictures, so its gallery has no Cover Art Archive or Discogs group and no spinner for a catalog's list.

`statusBar` draws the status bar, for a board of the whole screen: Close then sits under the bar and the picture is centred between the bar and the home indicator, as the app lays them out.

`state`: loading, a spinner over Loading the image… in the picture's place; failed, the centred notice Could not load image with Retry, which `details` gives Details for core's error behind it and `final` takes Retry from, for a picture file the phone cannot decode or a bug.

**In the code:** iOS: `IosLightbox` (`apps/bae-ios/bae/Modules/IosComponents/IosLightbox.swift`).
