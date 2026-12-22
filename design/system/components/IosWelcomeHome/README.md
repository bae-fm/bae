# IosWelcomeHome

The welcome screen's content in an `IosScreen` with no title: the logo and tagline over Your libraries, the libraries on this iPhone, each with its ellipsis menu, and Add library; the children follow. `empty` draws an iPhone with no library: a larger logo centred over `IosWelcomeActions`. `state` draws a library leaving (`removing`), a library that cannot be read (`unreadable`) or an unfinished join that cannot be read (`damaged-join`).

`menu` opens the first library's ellipsis menu with those items, words joined by commas.

**In the code:** iOS: `IosWelcomeHome` (`apps/bae-ios/bae/Modules/IosComponents/IosWelcomeHome.swift`), which takes the libraries' section and the children; `IosWelcomeLibraries` (`apps/bae-ios/bae/Modules/IosWelcome/IosWelcomeLibraries.swift`) draws the rows.
