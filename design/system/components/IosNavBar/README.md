# IosNavBar

A screen's navigation bar, 44 points tall: the back button in the accent, named by where it goes (`back`, such as Settings; `backLabel` names it for VoiceOver where the words leave it out), the `title` centred, or under the bar at the large title's size (`large`) on a screen at the top of its stack, and the screen's own actions at the end (`trailing`). `IosScreen` draws it when the screen has a title.

`titlePicture` and `titleStrength`: a person's page shows their small picture and name in the bar as the header scrolls under it, at a strength (0 to 1) in step with how much of the header has gone, 1 once the picture and the name are wholly gone.

**In the code:** iOS: `IosNavBar` (`bae-ios/bae/bae/Components/IosNavBar.swift`), whose back button closes the screen, or on a screen no navigation stack pushed runs the environment's `iosBack`.
