import AppKit
import BaeKit
import MacComponents
import Testing
import UniformTypeIdentifiers

@testable import ShotsHarness

/// The app's open and save panels, which a test answers at once, and the
/// folders it shows in Finder, which a test reads. A real panel is drawn out of
/// process: making one blocks the main thread until that process answers, and
/// its key and main changes reach the window at different times on each run, so
/// no test makes one. The window a test opens gets a presenter that makes a
/// panel of the test's own.
@MainActor
enum SystemPanel {
    /// What a panel showed when the app showed it.
    struct Shown {
        let name: String
        let prompt: String
        let hasAccessory: Bool
        /// The folder the panel opens in, as a path.
        let folder: String?

        @MainActor
        fileprivate init(_ panel: Panel) {
            name = panel.nameFieldStringValue
            prompt = panel.prompt
            hasAccessory = panel.accessoryView != nil
            folder = panel.directoryURL?.path
        }
    }

    /// A panel that stays open until the test answers it.
    struct OpenPanel {
        let panel: any FilePanel
        fileprivate let answered: (Answer) -> Void
    }

    /// How the person answers a panel.
    enum Answer {
        case cancel
        /// They accept a save panel as it stands: its folder and name.
        case save
        /// They choose this in an open panel.
        case choose(URL)
    }

    /// The panel a test's window makes, which is never on screen.
    @MainActor
    final class Panel: OpenFilePanel {
        var nameFieldStringValue = ""
        var directoryURL: URL?
        var prompt: String! = ""
        var canCreateDirectories = false
        var allowedContentTypes: [UTType] = []
        var accessoryView: NSView?
        var canChooseFiles = true
        var canChooseDirectories = false
        var allowsMultipleSelection = false
        /// What the person chose, once the panel is answered with OK.
        private(set) var url: URL?
        /// Whether the app made this panel to open, not to save.
        private let opens: Bool
        private let asked: Asked

        fileprivate init(opens: Bool, asked: Asked) {
            self.opens = opens
            self.asked = asked
        }

        func runModal() -> NSApplication.ModalResponse {
            asked.show(self)
            return respond(asked.answer)
        }

        func begin(
            completionHandler: @escaping (NSApplication.ModalResponse) -> Void
        ) {
            asked.show(self)
            guard asked.staysOpen else {
                completionHandler(respond(asked.answer))
                return
            }
            asked.keepOpen(
                OpenPanel(panel: self) {
                    completionHandler(self.respond($0))
                }
            )
        }

        private func respond(_ answer: Answer) -> NSApplication.ModalResponse {
            switch answer {
            case .cancel:
                return .cancel
            case .save:
                guard !opens else {
                    Issue.record("only a save panel can be saved as it stands")
                    return .cancel
                }
                // A panel that was given no folder saves in the temporary one.
                url = (directoryURL ?? .temporaryDirectory)
                    .appending(path: nameFieldStringValue)
                return .OK
            case .choose(let chosen):
                guard opens else {
                    Issue.record("only an open panel takes a chosen URL")
                    return .cancel
                }
                url = chosen
                return .OK
            }
        }
    }

    /// The panels the window asked to show.
    @MainActor
    final class Asked: FilePanelPresenter {
        private(set) var shown: Shown?
        /// How the panels answer: cancelled, unless a test goes on past one.
        var answer: Answer = .cancel
        /// Whether a panel that begins stays open until `answerOpen`, for a
        /// test that acts in it.
        var staysOpen = false
        /// The panel that stays open.
        private(set) var open: OpenPanel?
        /// The files and folders the window asked Finder to show, in order.
        private(set) var revealed: [Data] = []
        /// The paths of the folders the window asked Finder to open, in order.
        private(set) var opened: [String] = []
        /// Why Finder shows no folder it is asked to open, when a test sets it.
        var finderError: FinderError?

        func makeOpenPanel() -> any OpenFilePanel {
            Panel(opens: true, asked: self)
        }

        func makeSavePanel() -> any FilePanel {
            Panel(opens: false, asked: self)
        }

        func reveal(folder: Data) {
            revealed.append(folder)
        }

        func reveal(item: Data) {
            revealed.append(item)
        }

        func openInFinder(folderAt path: String) -> FinderError? {
            opened.append(path)
            return finderError
        }

        fileprivate func show(_ panel: Panel) {
            shown = Shown(panel)
        }

        fileprivate func keepOpen(_ panel: OpenPanel) {
            open = panel
        }

        /// Answers the panel that stays open with `answer`.
        func answerOpen() {
            open?.answered(answer)
            open = nil
        }
    }
}
