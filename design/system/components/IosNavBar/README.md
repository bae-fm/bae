# IosNavBar

A screen's navigation bar, 44 points tall: the back button in the accent, named by where it goes (`back`, such as Settings; `backLabel` names it for VoiceOver where the words leave it out), the `title` centred, or under the bar at the large title's size (`large`) on a screen at the top of its stack, and the screen's own actions at the end (`trailing`). `IosScreen` draws it when the screen has a title.

`titlePicture`, `titleShape` and `titleStrength`: a page shows its subject's small picture and name in the bar as the header scrolls under it, the picture in the shape the page's header draws it (`titleShape`: round for a person, the default; `cover`, the cover's rounded square, for an album or a work; `playlist`, the four-cover picture, for a playlist, whose `titlePicture` is its covers), and the name alone where the subject has no picture, at a strength (0 to 1) in step with how much of the header has gone, 1 once the picture and the name are wholly gone.

**In the code:** iOS: `IosNavBar` (`apps/bae-ios/bae/Modules/IosComponents/IosNavBar.swift`), whose back button closes the screen, or on a screen no navigation stack pushed runs the environment's `iosBack`.
