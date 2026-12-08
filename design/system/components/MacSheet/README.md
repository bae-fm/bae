# MacSheet

A panel rounded on every corner, just under the title bar, with its title bold at the top of the content. With `overlay`, a scrim dims the whole window behind it, title bar included; a board places such a sheet inside its window. macOS draws the window's traffic lights over the dimming and turns the close button off while the sheet is open. `onPanel`: the sheet hangs from a panel over the window, such as `MacModal`'s, so its dimming covers the panel and the lights, which the panel has dimmed already, and the window's close button stays on, since the window itself has no sheet. `centred`: macOS centres the sheet over the window instead, as it does over the welcome window. It draws the face every Mac sheet shares (`bae-m-face-sheet`): the raised colour, the panel's corners and a shadow, with no edge. `MacModal`, `MacAlert` and `MacSidePause` draw the same face. Ends with a `MacSheetFooter`. Cancel goes back one screen, and closes the sheet on the first one. No Back buttons.

`message` is the line under the title, in secondary text, as an alert's message: what the sheet asks for or reports. It's never drawn by hand in the body.

**In the code:** macOS: `MacSheet` (`Views/Components/MacSheet.swift`), the sheet's face, inside SwiftUI's `.sheet`; some sheets still draw their own header (`JoinRequestSheet`, `SyncSetupWizard`).
