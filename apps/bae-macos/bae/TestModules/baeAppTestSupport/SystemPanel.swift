import AppKit
import BaeKit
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
        /// The folder the panel opens in, as a path.
        let folder: String?

        @MainActor
        fileprivate init(_ panel: NSSavePanel) {
            name = panel.nameFieldStringValue
            prompt = panel.prompt
            hasAccessory = panel.accessoryView != nil
            folder = panel.directoryURL?.path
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
        /// The folder the person chooses in a folder panel they answer with
        /// `.OK`: a panel that never shows has no URL of its own for one.
        var chosenFolder: URL?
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

        func runModal(
            _ panel: NSSavePanel,
            reportingTo _: any BridgeBugReporter
        ) -> URL? {
            shown = Shown(panel)
            return chosen(in: panel, answered: answer)
        }

        func begin(
            _ panel: NSSavePanel,
            reportingTo _: any BridgeBugReporter
        ) async -> URL? {
            shown = Shown(panel)
            guard staysOpen else {
                return chosen(in: panel, answered: answer)
            }
            let response = await withCheckedContinuation {
                open = OpenPanel(panel: panel, answered: $0)
            }
            return chosen(in: panel, answered: response)
        }

        private func chosen(
            in panel: NSSavePanel,
            answered response: NSApplication.ModalResponse
        ) -> URL? {
            response == .OK ? chosenFolder ?? panel.url : nil
        }

        /// Answers the panel that stays open with `answer`.
        func answerOpen() {
            open?.answered.resume(returning: answer)
            open = nil
        }
    }
}
