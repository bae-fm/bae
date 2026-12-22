import Foundation
import Testing

@testable import MacServices

/// The sidebar lists the panes in `allCases` order, so the order the cases are
/// declared in is the order a person reads down the window: what the app looks
/// like, the library it holds, playing from it, the files that move to and
/// from storage, what this Mac keeps of them, getting releases in and out, the
/// servers and automation around it, then the app itself.
@MainActor
@Suite("The settings panes")
struct SettingsPaneOrderTests {
    @Test("the sidebar reads in the order the panes are declared")
    func theSidebarReadsInDeclaredOrder() {
        #expect(
            SettingsPage.allCases == [
                .appearance,
                .library,
                .playback,
                .transfers,
                .storage,
                .import,
                .saveAs,
                .subsonic,
                .automation,
                .about,
            ]
        )
    }

    /// Opening settings with no pane named lands on the first one the sidebar
    /// lists.
    @Test("settings open on the first pane")
    func settingsOpenOnTheFirstPane() {
        #expect(
            SettingsNavigation().selectedPage == SettingsPage.allCases.first
        )
    }
}
