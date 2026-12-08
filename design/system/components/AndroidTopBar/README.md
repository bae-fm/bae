# AndroidTopBar

A screen's bar, 64dp tall on the page's own colour: the back button, which every bar has (named to TalkBack by `backLabel`, such as "Back to Mara Quill"), the title (`title`), and at the end either `menu`, a choice that applies to the whole screen (History's whose plays) as its current value with a ⌄, which opens a menu of the choices, or `more`, the ⋮ that opens the screen's menu, named by its label ("Album options"). `AndroidScreen` draws it when the screen has a title. `AndroidDetailScreen` draws it with no title: back, and the ⋮ when the page has a menu.

`titlePicture`, `titleShape`, `titleStrength` and `tint`: a page shows its subject's small picture and name in the bar as the header scrolls under it, the picture in the shape the page's header draws it (`titleShape`: round for a person, the default; `cover`, the cover's rounded square, for an album or a work; `playlist`, the four-cover picture, for a playlist, whose `titlePicture` is its covers), and the name alone where the subject has no picture, and the bar takes the tint Material gives it once content is under it. `close` makes the leading button Close, for a screen that edits (Edit, Pictures), and `action` puts a text button at the bar's end (Save, Add picture…).

**In the code:** Android: `AndroidTopBar` (`ui/components/AndroidScreen.kt`), with the screen's own actions at its end.
