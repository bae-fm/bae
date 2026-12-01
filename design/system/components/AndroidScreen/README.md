# AndroidScreen

Holds `AndroidSection`s over `AndroidCard`s under the screen's bar (`AndroidTopBar`: `title`, `backLabel`, `menu`). Every screen's bar has its back arrow, named Back, or Back to library (`backLabel`) on a screen the library opened, such as History or Playlists.

The screen draws a dialog or sheet placed among its content over the whole screen: its scrim covers the bars and the now playing bar too, and a dialog centres on the screen. A board never wraps the screen in a box to position it.

`keyboard` draws the keyboard up (`AndroidKeyboard`) and fits the screen, and a dialog over it, in the space above. Every board where a text field has focus draws it: a field is never shown focused with the keyboard down.

`close` and `action`: a screen that edits has Close as its leading button and a text button at the bar's end (Save).

**In the code:** Android: `AndroidScreen` (`ui/components/AndroidScreen.kt`), the bar over the screen's own column; `SettingsDestinationScreen` is the navigator's switch over settings destinations, not this.
