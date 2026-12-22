import AppKit
import MacComponents

@testable import ShotsHarness

/// The app's open and save panels, which a test answers at once. A real panel
/// is drawn out of process and its key and main changes reach the window at
/// different times on each run, so no test shows one: the window a test opens
/// gets a presenter that reads each panel and answers it.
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

    /// The panels the window asked to show.
    @MainActor
    final class Asked: FilePanelPresenter {
        private(set) var shown: Shown?
        /// How the panels answer: cancelled, unless a test goes on past one.
        var answer: NSApplication.ModalResponse = .cancel

        func runModal(_ panel: NSSavePanel) -> NSApplication.ModalResponse {
            shown = Shown(panel)
            return answer
        }

        func begin(_ panel: NSSavePanel) async -> NSApplication.ModalResponse {
            shown = Shown(panel)
            return answer
        }
    }
}
