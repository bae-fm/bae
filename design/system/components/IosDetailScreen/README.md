# IosDetailScreen

A page about one thing, opened from the library: the bar with the back button, named by the screen it goes back to (`back`, Albums unless given), and More when the page has a menu (`menu`); the page's content; and the mini player over the foot. `keyboard` draws the keyboard up, with no mini player.

`titlePicture`, `titleShape` and `titleStrength`: a page shows its subject's small picture (round for a person, `cover` for an album or a work, `playlist` for a playlist, as `IosNavBar` says) and name in the bar (`IosNavBar`) as the header scrolls under it.

`scrolled` places the end of the page above the mini player. The navigation bar clips the content that extends above it.

`dimmed` dims the whole screen, the bars, the mini player, the keyboard and the home indicator included, while a track row's long-press menu is open: `IosTrackRow` draws the pressed row and its menu over the dim, as an iOS context menu does.

**In the code:** iOS: `IosDetailScreen` (`apps/bae-ios/bae/Modules/IosComponents/IosDetailScreen.swift`).
