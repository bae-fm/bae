import BaeKit
import BaeKitViews
import MacServices
import SwiftUI

/// The library's page heading: the current browser mode, whose menu switches
/// modes. Its label draws `words`, which the heading sizes and collapses in
/// its own layout pass (`MacLibraryHeading`); the button fills the frame
/// the heading gives it.
struct MacLibraryHeadingViewMenu: View {
    @CountsBody(MacLibraryHeadingViewMenu.self)
    private var countsBody

    let words: LibraryModeTitleWords

    @Environment(UiStore.self)
    private var uiStore

    var body: some View {
        MacButton(
            kind: .plain,
            menu: {
                MacLibraryViewMenu(selected: uiStore.libraryBrowserMode) {
                    mode in
                    uiStore.setLibraryBrowserMode(mode)
                }
            }
        ) {
            LibraryModeTitle(
                words: words,
                name: uiStore.libraryBrowserMode.displayName
            )
        }
        .accessibilityLabel(uiStore.libraryBrowserMode.displayName)
        .countsLayout(countsBody)
    }
}
