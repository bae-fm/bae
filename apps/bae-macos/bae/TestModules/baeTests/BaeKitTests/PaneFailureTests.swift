import BaeKit
import Foundation
import Testing

/// The banner states the failure core stored for the pane's last command:
/// why it failed, and what the command was doing where that helps.
@Suite("A pane command's stored failure")
struct PaneFailureTests {
    private static let refused = BridgeError.Diagnostic(
        category: .candidateImportInProgress,
        detail: "the import is already running"
    )

    private static var why: String {
        DisplayError(refused)?.line ?? ""
    }

    private static func line(_ command: BridgePaneCommand) -> String? {
        BridgePaneFailure(command: command, error: refused).displayError?.line
    }

    @Test("an import command's failure is stated as why it failed")
    func importCommandsStateWhy() {
        #expect(!Self.why.isEmpty)
        #expect(Self.line(.import) == Self.why)
    }

    @Test("a change to what identification asks says which it was")
    func choiceChangesSayWhatChanged() {
        #expect(
            Self.line(.changeLookups)
                == String(
                    localized:
                        "Could not change what identification looks up: \(Self.why)"
                )
        )
        #expect(
            Self.line(.changeSearchWords)
                == String(
                    localized:
                        "Could not change what identification searches by: \(Self.why)"
                )
        )
        #expect(
            Self.line(.changeAgreements)
                == String(
                    localized:
                        "Could not change what counts as an agreement: \(Self.why)"
                )
        )
    }

    @Test("the stated failure keeps the error's cause")
    func theCauseStays() {
        let cause = "the lookups could not be saved"
        let failure = BridgePaneFailure(
            command: .changeLookups,
            error: .Diagnostic(category: .database, detail: cause)
        )
        #expect(failure.displayError?.detail == cause)
    }

    @Test("reading the file tags says so")
    func readingFileTagsSaysSo() {
        #expect(
            Self.line(.readFileTags)
                == String(localized: "Could not read file tags: \(Self.why)")
        )
    }
}
