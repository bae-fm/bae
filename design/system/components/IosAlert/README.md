# IosAlert

What asks the person to decide, centred over a dimmed screen: its `title`, the `message` under it, any content under the message (the children, such as a quiet `IosNotice` or an `IosMatchCode`), and its `buttons`. Two buttons are side by side when the words of each fit on one line there, and stacked otherwise, the second on top, so pass the one that dismisses or declines first. Three or more are stacked in their order. Each button is `{ label, preferred, destructive }`: `preferred` draws the one the person most likely wants in the accent and the bold weight, `destructive` draws in red, and every other button draws in the text colour, so one button has colour.

An alert keeps a margin above and below it. When it is too tall for the space left, the title, the message and the content under it scroll together, and the hairline and the buttons stay under them.

**In the code:** iOS: `IosAlert` (`apps/bae-ios/bae/Modules/IosComponents/IosAlert.swift`), placed in an `IosScreen`'s overlay while it shows.
