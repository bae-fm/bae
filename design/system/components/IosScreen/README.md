# IosScreen

One iPhone screen, 402 by 874 points: the status bar, the navigation bar when the screen has a `title` (`IosNavBar`: `large`, `back`, `backLabel`, `trailing`; `menu` ends the bar in an `IosPullDownButton` that shows the screen's current choice, such as Everyone on History), the screen's content, and the home indicator. Settings screens hold `IosSection`s of `IosList`s.

The screen draws an `IosAlert` or `IosSheet` placed among its content over the whole screen, the bars included. A board never wraps the screen in a box to position it.

`keyboard` draws the keyboard up (`IosKeyboard`) and fits the screen in the space above it. An alert or sheet then draws over that space, above the keyboard. Every board where a text field has focus draws it.

**In the code:** iOS: none yet.
