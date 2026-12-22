# IosCastRow

A receiver, in the Playback settings, as `AndroidCastRow` on iOS: its kind's SF Symbol, its name, and its kind under it (Chromecast, AirPlay, UPnP); or, with no receiver, the list's own wait (`waiting` alone: Looking for receivers…). The receiver playing (`active`) says Playing under its name in the accent, with the symbol in the accent and Disconnect at its end. While bae connects to a receiver or waits for its owner to accept (`waiting`, the words), the words stand in place of its kind, with a spinner before the row's end.

In the Playback settings (`menu`) every row ends in the ellipsis instead: its menu holds Details…, a sheet of what bae knows of the receiver, and, on the one playing, Disconnect. `menuOpen` draws that menu open over the button, or, with `menuUp`, upward, as iOS opens it from a row lower on a screen. `menuRight` moves the open menu that many points in from the button's end, for a list with no section around it, as in the preview. VoiceOver names each row's button by its receiver, such as *Options for Kitchen*.

**In the code:** iOS: `IosCastRow` (`apps/bae-ios/bae/Modules/IosComponents/IosCastRow.swift`).
