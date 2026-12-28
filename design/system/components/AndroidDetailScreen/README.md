# AndroidDetailScreen

An album's, artist's or composer's page: the back arrow alone, which screen readers name Back to library, or Back to and the list it returns to (`back`, such as artists), or Back on a page opened over another page (`previous`), `menu` for the page's options, the page's content, which carries its own padding (the album page's is `AndroidAlbumPageContent`; an artist's rows pad themselves), the now playing bar.

The screen draws a dialog or sheet placed among its content over the whole screen: its scrim covers the bars and the now playing bar too, and a dialog centres on the screen. A board never wraps the screen in a box to position it.

The screen draws its bar with `AndroidTopBar`, with no title: the back button, named for where it goes (`back`: the page's name, or the library; a page opened over another page, `previous`, is plain Back), and the ⋮ when `menu` is set.

`title`, `titlePicture`, `titleShape`, `titleStrength` and `tint`: a page shows its subject's small picture (round for a person, `cover` for an album or a work, `playlist` for a playlist, as `AndroidTopBar` says) and name in the bar as the header scrolls under it, at a strength in step with how much of the header has gone, and the bar takes the tint Material gives it once content is under it.

**In the code:** Android: `AndroidDetailScreen` (`ui/components/AndroidDetailScreen.kt`), taking the page's content, its menu as `actions` and the now playing bar as a slot; the album, artist, composer and work pages place it.
