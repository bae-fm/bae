# IosNavBar

A screen's navigation bar, 44 points tall: the back button in the accent, named by where it goes (`back`, such as Settings; `backLabel` names it for VoiceOver where the words leave it out), the `title` centred, or under the bar at the large title's size (`large`) on a screen at the top of its stack, and the screen's own actions at the end (`trailing`). `IosScreen` draws it when the screen has a title.

**In the code:** iOS: `IosNavBar` (`bae-ios/bae/bae/Components/IosNavBar.swift`), whose back button closes the screen, or on a screen no navigation stack pushed runs the environment's `iosBack`.
