# IosScreen

One iPhone screen, 402 by 874 points: the status bar, the navigation bar when the screen has a `title` (`IosNavBar`: `large`, `back`, `backLabel`, `trailing`; `menu` ends the bar in an `IosPullDownButton` that shows the screen's current choice, such as Everyone on History), the screen's content, and the home indicator. Settings screens hold `IosSection`s of `IosList`s.

The screen draws an `IosAlert` or `IosSheet` placed among its content over the whole screen, the bars included, and hides the bars and content from VoiceOver, which reaches only the alert or sheet, as iOS presents them. A board never wraps the screen in a box to position it.

`keyboard` draws the keyboard up (`IosKeyboard`) and fits the screen in the space above it. An alert or sheet then draws over that space, above the keyboard. Every board where a text field has focus draws it.

`scrolled` draws the content scrolled to its foot: the content's end sits above the home indicator and what overflows at the top clips under the bar, as a scroll view's does.

`dimmed` dims the whole screen, the bars, the keyboard and the home indicator included, while a track row's long-press menu is open: `IosTrackRow` draws the pressed row and its menu over the dim, as an iOS context menu does.

**In the code:** iOS: `IosScreen` (`apps/bae-ios/bae/Modules/IosComponents/IosScreen.swift`), which hides the system's navigation bar and draws an `IosNavBar`; a `menu` is an `IosPullDownButton` given as `trailing`, an `IosAlert` goes in the screen's overlay, and the system draws the status bar, the home indicator and the keyboard and fits the screen above the keyboard.
