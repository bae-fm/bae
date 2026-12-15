import AppKit
import MacComponents

@testable import ShotsHarness

/// The app's open and save panels, which a test answers at once. A real panel
/// is drawn out of process and its key and main changes reach the window at
/// different times on each run, so no test shows one: the app's panels go
/// through `FilePanels.presenter`, and the test's presenter reads each panel
/// and cancels it.
@MainActor
enum SystemPanel {
    /// What a panel showed when the test cancelled it.
    struct Shown {
        let name: String
        let prompt: String
        let hasAccessory: Bool

        @MainActor
        fileprivate init(_ panel: NSSavePanel) {
            name = panel.nameFieldStringValue
            prompt = panel.prompt
            hasAccessory = panel.accessoryView != nil
        }
    }

    /// The panels the app asked to show since the test began answering.
    @MainActor
    final class Asked: FilePanelPresenter {
        private(set) var shown: Shown?

        func runModal(_ panel: NSSavePanel) -> NSApplication.ModalResponse {
            shown = Shown(panel)
            return .cancel
        }

        func begin(_ panel: NSSavePanel) async -> NSApplication.ModalResponse {
            shown = Shown(panel)
            return .cancel
        }
    }

    /// Makes the app cancel each panel it shows at once, until `afterwards`
    /// runs the restore it is given.
    static func cancelAtOnce(
        afterwards: (@escaping @MainActor () -> Void) -> Void
    ) -> Asked {
        let asked = Asked()
        let before = FilePanels.presenter
        FilePanels.presenter = asked
        afterwards { FilePanels.presenter = before }
        return asked
    }
}
