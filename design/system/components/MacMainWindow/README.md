# MacMainWindow

The main window every library and playback board sits in: the title bar (Library and Import, search, Activity, Settings), the content, and the now playing bar along the bottom. The `track…` props feed the bar; leave `trackTitle` out when nothing has played. A sheet or an alert over the window goes among its children, so its scrim dims the whole window, title bar and now playing bar included. macOS draws the traffic lights over a sheet's or a modal's dimming, and under an alert's. While a sheet is open, it turns the close button off.

`inactive`: another window, such as the save panel, is the key window, so macOS draws the window's traffic lights grey. The app's own title bar draws the same either way.

The window draws its own frame, the rounded window with its traffic lights 15 pt from its left and 16 pt from its top, where the app's `TrafficLightOffset` moves them, as the app's `MainWindowChrome` does; its title bar with `MacTitleBar` (`section`, `search`, `searchFocused`, `sync`, `avatar`, `avatarImage` go to it) and its bar with `MacNowPlayingBar`.

**In the code:** macOS: `MacMainWindow` (`apps/bae-macos/bae/Modules/bae/MacMainWindow.swift`), the layout, with `MacMainWindowContainer` (`apps/bae-macos/bae/Modules/bae/MacMainWindowContainer.swift`) reading the stores for it and `MacTitleBar`, `MacSearchField` and `MacActivityButton` (`apps/bae-macos/bae/Modules/bae/MacTitleBar.swift`, `apps/bae-macos/bae/Modules/MacComponents/MacSearchField.swift` and `apps/bae-macos/bae/Modules/bae/MacActivityButton.swift`).
