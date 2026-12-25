import AppKit
import MacComponents

@testable import ShotsHarness

/// The app's open and save panels, which a test answers at once, and the
/// folders it shows in Finder, which a test reads. A real panel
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

    /// A panel that stays open until the test answers it.
    struct OpenPanel {
        let panel: NSSavePanel
        fileprivate let answered:
            CheckedContinuation<NSApplication.ModalResponse, Never>
    }

    /// The panels the window asked to show.
    @MainActor
    final class Asked: FilePanelPresenter {
        private(set) var shown: Shown?
        /// How the panels answer: cancelled, unless a test goes on past one.
        var answer: NSApplication.ModalResponse = .cancel
        /// Whether a panel that begins stays open until `answerOpen`, for a
        /// test that acts in it.
        var staysOpen = false
        /// The panel that stays open.
        private(set) var open: OpenPanel?
        /// The folders the window asked Finder to show, in order.
        private(set) var revealed: [Data] = []
        /// The paths of the folders the window asked Finder to open, in order.
        private(set) var opened: [String] = []
        /// Why Finder shows no folder it is asked to open, when a test sets it.
        var finderError: FinderError?

        func reveal(folder: Data) {
            revealed.append(folder)
        }

        func openInFinder(folderAt path: String) -> FinderError? {
            opened.append(path)
            return finderError
        }

        func runModal(_ panel: NSSavePanel) -> NSApplication.ModalResponse {
            shown = Shown(panel)
            return answer
        }

        func begin(_ panel: NSSavePanel) async -> NSApplication.ModalResponse {
            shown = Shown(panel)
            guard staysOpen else { return answer }
            return await withCheckedContinuation {
                open = OpenPanel(panel: panel, answered: $0)
            }
        }

        /// Answers the panel that stays open with `answer`.
        func answerOpen() {
            open?.answered.resume(returning: answer)
            open = nil
        }
    }
}
