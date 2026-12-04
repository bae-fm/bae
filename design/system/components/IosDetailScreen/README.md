# IosDetailScreen

A page about one thing, opened from the library: the bar with the back button, named by the screen it goes back to (`back`, Albums unless given), and More when the page has a menu (`menu`); the page's content, which runs on under the mini player and the home indicator, as a scroll view's does; and the mini player over the foot. `keyboard` draws the keyboard up, with no mini player.

`titlePicture` and `titleStrength`: a person's page shows their small picture and name in the bar (`IosNavBar`) as the header scrolls under it.

`dimmed` dims the whole screen, the bars, the mini player, the keyboard and the home indicator included, while a track row's long-press menu is open: `IosTrackRow` draws the pressed row and its menu over the dim, as an iOS context menu does.

**In the code:** iOS: `IosDetailScreen` (`bae-ios/bae/bae/Components/IosDetailScreen.swift`).
