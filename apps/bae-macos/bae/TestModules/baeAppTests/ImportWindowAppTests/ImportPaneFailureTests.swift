import AppKit
import BaeKit
import FakeCore
import Foundation
import Testing

@testable import Fixtures
@testable import MacServices
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// What the import pane says of a command that failed on its folder. Spec
/// §3.7, step 6.
@MainActor
@Suite("A failed command in an import folder's pane")
struct ImportPaneFailureTests {
    private static let cause = "the disc would not read"

    private static let failure = BridgePaneFailure(
        command: .readFileTags,
        error: .Diagnostic(category: .database, detail: cause)
    )

    /// The folder's reads with the failed command stored.
    private static let failed = FakeImportCandidates.Candidate(
        MappingFixtures.reads(
            mapping: nil,
            paneFailure: failure,
            candidateKey: ImportPaneFixture.key,
            folderName: ImportPaneFixture.title
        )
    )

    /// The same folder once a grouping's block keeps it from being worked on,
    /// with its pane left on Find online.
    private static let blocked = FakeImportCandidates.Candidate(
        MappingFixtures.reads(
            mapping: nil,
            paneFailure: failure,
            actionable: false,
            presentation: .findOnline,
            candidateKey: ImportPaneFixture.key,
            folderName: ImportPaneFixture.title
        )
    )

    @Test("The draft states the failure once, with its cause behind Details")
    func draftStatesTheFailure() async throws {
        try await ImportPaneFixture.open(candidate: Self.failed) { run in
            try await Self.checkStatement(
                in: run,
                opening: .openDraftFailureDetails
            )
        }
    }

    @Test("Find online states the failure once, with its cause behind Details")
    func findOnlineStatesTheFailure() async throws {
        try await ImportPaneFixture.open(candidate: Self.failed) { run in
            try run.press("Search")
            try await run.settled("Find online to open") {
                run.calls("import.subscribeCandidateSearchHead").count == 1
            }
            try #require(try run.element(named: "Back", as: .button) != nil)
            try await Self.checkStatement(
                in: run,
                opening: .openFindOnlineFailureDetails
            )
        }
    }

    @Test("A blocked folder's failure still opens its cause on Find online")
    func blockedFindOnlineStatesTheFailure() async throws {
        try await ImportPaneFixture.open(candidate: Self.blocked) { run in
            try await run.settled("Find online to open") {
                run.calls("import.subscribeCandidateSearchHead").count == 1
            }
            try await Self.checkStatement(
                in: run,
                opening: .openFindOnlineFailureDetails
            )
        }
    }

    /// Checks that the window states the failure's line once, then presses
    /// Details and checks that the alert shows the cause.
    private static func checkStatement(
        in run: HarnessWindow,
        opening: ImportPaneInteraction
    ) async throws {
        let line = try #require(failure.displayError?.line)
        let stated = try run.texts()
            .filter {
                $0.text.replacingOccurrences(of: "\u{00a0}", with: " ") == line
            }
        #expect(stated.count == 1, "\(run.shownWords())")
        try await run.withKeyFocus {
            let details = try run.control("Details")
            let over = try await run.overBudget(.importPane(opening)) {
                try HostedInput.click(details, in: run.window)
                try await run.settled("Details to open the failure's alert") {
                    run.window.attachedSheet != nil
                }
            }
            let alert = try #require(run.window.attachedSheet)
            #expect(
                try run.alertWords(in: alert).contains { $0.contains(cause) }
            )
            HostedInput.press(try run.button("OK", of: alert))
            try await run.settled("the alert to close") {
                run.window.attachedSheet == nil
            }
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }
}
