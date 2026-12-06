import BaeKit
import SwiftUI

/// The library's page heading: the current browser mode, whose menu switches
/// modes. Its label draws `words`, which the heading sizes and collapses in
/// its own layout pass (`LibraryHeadingNSView`); the button fills the frame
/// the heading gives it.
struct LibraryModeHeading: View {
    let words: LibraryModeTitleWords

    @Environment(UiStore.self)
    private var uiStore
    @Environment(\.motionRecorder)
    private var motionRecorder

    var body: some View {
        #if DEBUG
            motionRecorder?.did(.headingBody)
        #endif
        return MacButton(
            kind: .plain,
            menu: {
                LibraryModeButtons(selected: uiStore.libraryBrowserMode) {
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
    }
}
