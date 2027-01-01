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

    @Test("a library that this Mac keeps has no Transfers pane")
    func aLibraryKeptOnThisComputerListsNoTransfers() {
        #expect(SettingsPage.pages(keptHere: false) == SettingsPage.allCases)
        #expect(
            SettingsPage.pages(keptHere: true)
                == SettingsPage.allCases.filter { $0 != .transfers }
        )
    }

    @Test("a step passes over a pane that the sidebar does not list")
    func stepsPassOverAPageThatIsNotListed() {
        let navigation = SettingsNavigation()
        navigation.selectedPage = .playback
        navigation.step(by: 1, in: SettingsPage.pages(keptHere: true))
        #expect(navigation.selectedPage == .storage)
    }

    @Test("a step past either end of the sidebar stays on that end")
    func stepsStopAtTheEnds() {
        let navigation = SettingsNavigation()
        navigation.step(by: .max, in: SettingsPage.allCases)
        #expect(navigation.selectedPage == .about)
        navigation.step(by: 1, in: SettingsPage.allCases)
        #expect(navigation.selectedPage == .about)
        navigation.step(by: .min, in: SettingsPage.allCases)
        #expect(navigation.selectedPage == .appearance)
        navigation.step(by: -1, in: SettingsPage.allCases)
        #expect(navigation.selectedPage == .appearance)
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
