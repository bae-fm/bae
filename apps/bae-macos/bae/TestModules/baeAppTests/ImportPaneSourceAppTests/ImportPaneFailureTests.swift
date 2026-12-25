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
@testable import baeImportTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// What the import pane says of a command that failed on its folder, and of a
/// read of Find online that failed. Spec §3.7, step 6.
@MainActor
@Suite("Failures in an import folder's pane")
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

    /// A folder whose pane was left on Find online.
    private static let onFindOnline = FakeImportCandidates.Candidate(
        MappingFixtures.reads(
            mapping: nil,
            presentation: .findOnline,
            candidateKey: ImportPaneFixture.key,
            folderName: ImportPaneFixture.title
        )
    )

    /// The same, once a grouping's block keeps it from being worked on.
    private static let blockedOnFindOnline = FakeImportCandidates.Candidate(
        MappingFixtures.reads(
            mapping: nil,
            actionable: false,
            presentation: .findOnline,
            candidateKey: ImportPaneFixture.key,
            folderName: ImportPaneFixture.title
        )
    )

    private static let readCause = "the library would not read"

    private static let readFailure = BridgeError.Diagnostic(
        category: .database,
        detail: readCause
    )

    @Test("The draft states the failure once, with its cause behind Details")
    func draftStatesTheFailure() async throws {
        try await ImportPaneFixture.open(candidate: Self.failed) { run in
            try await Self.checkStatement(
                in: run,
                line: try #require(Self.failure.displayError?.line),
                cause: Self.cause,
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
                line: try #require(Self.failure.displayError?.line),
                cause: Self.cause,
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
                line: try #require(Self.failure.displayError?.line),
                cause: Self.cause,
                opening: .openFindOnlineFailureDetails
            )
        }
    }

    @Test("A failed read of the run's state is stated in Automatic's place")
    func aFailedReadOfTheRunIsStated() async throws {
        try await ImportPaneFixture.open(
            candidate: Self.blockedOnFindOnline
        ) { run in
            try await run.settled("Find online to open") {
                run.calls("import.subscribeCandidateRuntime").count == 1
            }
            run.app.handle.fakeImport.candidateSearch.failRuntime(
                of: ImportPaneFixture.key,
                Self.readFailure
            )
            try await Self.checkReadStatement(in: run)
        }
    }

    @Test("A failed read of the matches is stated under the identifiers")
    func aFailedReadOfTheMatchesIsStated() async throws {
        try await ImportPaneFixture.open(candidate: Self.onFindOnline) { run in
            try await run.settled("Find online to open") {
                run.calls("import.subscribeCandidateCards").count == 1
            }
            let search = run.app.handle.fakeImport.candidateSearch
            search.owe(
                runtime: BridgeCandidateRuntimeSnapshot(
                    identifyState: .state(
                        state: .found(
                            run: PreviewData.identifyRunNothingFound,
                            trackCount: 10,
                            narrowedOutCount: 0,
                            folderCheck: nil,
                            offersSharedAlbum: false
                        )
                    ),
                    hasGroups: true
                ),
                of: ImportPaneFixture.key
            )
            search.failMatches(of: ImportPaneFixture.key, Self.readFailure)
            try await Self.checkReadStatement(in: run)
        }
    }

    @Test("A failed read of the typed search is stated under the form")
    func aFailedReadOfTheSearchIsStated() async throws {
        try await ImportPaneFixture.open { run in
            try run.press("Search")
            try await run.settled("Find online to open") {
                run.calls("import.subscribeCandidateSearchHead").count == 1
            }
            run.app.handle.fakeImport.candidateSearch.failSearch(
                of: ImportPaneFixture.key,
                Self.readFailure
            )
            try await Self.checkReadStatement(in: run)
        }
    }

    /// Waits until the pane states the failed read, checks that no alert
    /// opened by itself, then checks the statement as a failed command's.
    private static func checkReadStatement(in run: HarnessWindow) async throws {
        let line = try #require(DisplayError(readFailure)?.line)
        try await run.settled("the pane to state the failed read") {
            try statements(of: line, in: run) > 0
        }
        try #require(run.window.attachedSheet == nil)
        try await checkStatement(
            in: run,
            line: line,
            cause: readCause,
            opening: .openFindOnlineFailureDetails
        )
    }

    private static func statements(
        of line: String,
        in run: HarnessWindow
    ) throws -> Int {
        try run.texts()
            .filter {
                $0.text.replacingOccurrences(of: "\u{00a0}", with: " ") == line
            }
            .count
    }

    /// Checks that the window states the failure's line once, then presses
    /// Details and checks that the alert shows the cause.
    private static func checkStatement(
        in run: HarnessWindow,
        line: String,
        cause: String,
        opening: ImportPaneInteraction
    ) async throws {
        let stated = try statements(of: line, in: run)
        #expect(stated == 1, "\(run.shownWords())")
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
