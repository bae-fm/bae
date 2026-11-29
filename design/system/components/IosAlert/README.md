# IosAlert

What asks the person to decide, centred over a dimmed screen: its `title`, the `message` under it, any content under the message (the children, such as a quiet `IosNotice` or an `IosMatchCode`), and its `buttons`, side by side when there are two and stacked when there are more, or when two are `stacked` because their words don't fit side by side. Each button is `{ label, preferred, destructive }`: `preferred` draws the one the person most likely wants in the bold weight, `destructive` in red.

**In the code:** iOS: `IosAlert` (`bae-ios/bae/bae/Components/IosAlert.swift`), placed in an `IosScreen`'s overlay while it shows.
