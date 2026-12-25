import AppKit
import BaeKit
import FakeCore
import Foundation
import Testing

@testable import BaeKitStore
@testable import MacServices
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeImportTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// What the import list shows where its rows go when it has none.
@MainActor
@Suite("The import list with no rows")
struct ImportListStatesTests {
    @Test("a filter that leaves the list empty says No matches")
    func aNarrowedListWithNoRowsSaysSo() async throws {
        try await ImportListFixture.open { run in
            try await run.withKeyFocus {
                let field = try run.middle(of: "Filter", as: .textField)
                try run.click(at: field)
                try await run.settled()
                let over = try await run.overBudget(
                    .importList(.search),
                    settling: "the text filter to apply",
                    until: { true }
                ) {
                    try run.type("9")
                }
                #expect(try run.lists("No matches"))
                #expect(try !run.lists("Nothing here yet"))
                #expect(try !run.lists("Release 01"))
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("before the first read answers, the list shows no words")
    func anUnansweredReadShowsNothing() async throws {
        let read = "ImportListCountSubscription"
        let handle = ImportListFixture.handle()
        handle.line.hold(read: read)
        try await HarnessWindow.open(handle: handle) {
            ImportListFixture.window
        } _: { run in
            run.target.uiStore.navigateToImport()
            try await run.settled()
            let field = run.frame(
                of: try run.control("Filter", as: .textField)
            )
            let listed = {
                try run.texts()
                    .filter {
                        $0.frame.minY > field.maxY
                            && $0.frame.midX < field.maxX
                    }
                    .map(\.text)
            }
            #expect(try listed() == [])

            #expect(run.app.line.handOn(read: read))
            try await run.settled()
            #expect(try listed().contains("Release 01"))
        }
    }

    @Test("Details on a failed read shows its causes")
    func detailsShowsAFailedReadsCauses() async throws {
        let failing = Recorded(true)
        try await ImportListFixture.open(answers: Self.fixture(failing)) {
            run in
            try await run.withKeyFocus {
                let details = try run.control("Details")
                let over = try await run.overBudget(
                    .importList(.showListFailureDetails)
                ) {
                    try HostedInput.click(details, in: run.window)
                    try await run.settled("Details to open the alert") {
                        run.window.attachedSheet != nil
                    }
                }
                let alert = try #require(run.window.attachedSheet)
                #expect(
                    try run.alertWords(in: alert)
                        .contains { $0.contains(Self.cause) }
                )
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test(
        "a failed read says the import list could not be read, and Retry reads it again"
    )
    func retryReadsAFailedListAgain() async throws {
        let failing = Recorded(true)
        try await ImportListFixture.open(answers: Self.fixture(failing)) {
            run in
            #expect(try run.lists("The import list could not be read"))
            let reads = run.calls("importList.subscribeListCount")
            #expect(reads.count == 1)
            failing.change { $0 = false }
            try await run.withKeyFocus {
                let over = try await run.overBudget(
                    .importList(.retryFailedList),
                    settling: "the list to be read again",
                    until: { true }
                ) {
                    try run.press("Retry")
                }
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
            #expect(
                run.calls("importList.subscribeListCount") == reads + reads
            )
            #expect(try run.lists("Release 01"))
            #expect(try !run.lists("The import list could not be read"))
        }
    }

    private static let cause = "the database is locked"

    /// One release, which no read returns while `failing` holds true.
    private static func fixture(_ failing: Recorded<Bool>)
        -> FakeImportList.Fixture
    {
        let row = ImportListFixture.item("Release 01")
        return .init(
            summary: .init(hasWatchedFolders: true, hasGroups: false),
            entries: [],
            list: { [cause] _ in
                guard !failing.value else {
                    throw BridgeError.Diagnostic(
                        category: .databaseBusy,
                        detail: cause
                    )
                }
                return .init(
                    rows: [row],
                    count: .init(
                        rows: 1,
                        narrowed: nil,
                        tabs: .init(pending: 1, done: 0, skipped: 0)
                    )
                )
            },
            change: { _, _, _ in .init(opening: .top, left: []) }
        )
    }
}
