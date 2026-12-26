import AppKit
import BaeKit
import BaeKitViews
import FakeCore
import Foundation
import Testing

@testable import Fixtures
@testable import MacServices
@testable import ReleaseEditing
@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeImportTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// The commands and rows of Find online in a Found folder's import pane, over
/// the fake core. Spec §3.5.
@MainActor
@Suite("Find online's commands in an import folder's pane")
struct FindOnlineCommandTests {
    static let selectCall = "import.selectCandidateRelease"
    static let cancelCall = "import.cancelCandidateIdentification"
    static let keepCall = "import.keepCandidateDraft"
    static let linkCall = "import.linkCandidateSharedAlbum"
    static let retryCall = "import.retryCandidateSearch"

    /// The catalog numbers of the two pressings identification found.
    static let firstPressing = "1871-2"
    static let secondPressing = "6006-2"

    nonisolated static let cause = "the queue could not be read"
    nonisolated static let refusal = BridgeError.Diagnostic(
        category: .database,
        detail: cause
    )

    /// The presses land where the first folder's *Search* was: while the pane
    /// still shows that folder, and once it shows the second one, which has
    /// no search form open.
    @Test("A button of the folder shown before sends no search")
    func aPreviousCandidatesButtonsSendNoCall() async throws {
        try await ImportPaneFixture.openInMainWindow(
            candidate: Self.onFindOnline()
        ) { fake in
            ImportPaneLookupTests.answerSearch(fake)
            Self.addSecondFolderOnFindOnline(to: fake)
        } _: { run in
            try await run.withKeyFocus {
                try await ImportPaneLookupTests.fillSearchForm(in: run)
                let search = try Self.formSearchButton(in: run)
                let lastRead = "ImportCandidateLeftOutSubscription"
                run.app.line.hold(read: lastRead)
                try await ImportPaneLookupTests.showSecondFolder(in: run)

                // The first folder still shows, while the second one is read.
                let overBefore = try await run.overBudget(
                    .importPane(.pressPreviousFoldersSearch)
                ) {
                    try HostedInput.click(search, in: run.window)
                }
                #expect(run.calls("import.startCandidateSearch").isEmpty)
                #expect(run.app.line.handOn(read: lastRead))
                try await run.settled("the second folder to show")

                let over = try await run.overBudget(
                    .importPane(.pressPreviousFoldersSearch)
                ) {
                    try HostedInput.click(search, in: run.window)
                }
                #expect(run.calls("import.startCandidateSearch").isEmpty)
                #expect(try run.element(named: "Back", as: .button) != nil)
                #expect(
                    try run.element(named: "Artist", as: .textField) == nil
                )
                let allOver = overBefore + over
                #expect(
                    allOver.isEmpty,
                    "\(allOver.joined(separator: "\n"))"
                )
            }
        }
    }

    @Test("Find online keeps the folder before's results until the next's show")
    func findOnlineKeepsThePreviousFoldersResultsUntilTheNextOnesReadsAnswer()
        async throws
    {
        let lastRead = "CandidateRuntimeSubscription"
        let reads = "import.subscribeCandidateRuntime"
        // A catalog number that only the second folder's matches list.
        let secondFoldersPressing = "AL-1234"
        try await ImportPaneFixture.openInMainWindow(
            candidate: Self.onFindOnline()
        ) { fake in
            Self.addSecondFolderOnFindOnline(to: fake)
        } _: { run in
            try await run.withKeyFocus {
                try await Self.showMatches(in: run)
                let table = try ImportListFixture.table(in: run)
                run.app.line.hold(read: lastRead)
                let overLeaving = try await run.overBudget(
                    .importPane(.leaveFindOnlineForAFolderBeingRead),
                    settling: "the second folder's results to be read",
                    until: { run.calls(reads).count == 2 }
                ) {
                    try HostedInput.click(row: 1, in: table)
                }
                #expect(try run.lists(Self.firstPressing))
                #expect(
                    try run.element(named: "Back", as: .button)?.enabled
                        == false
                )
                let overPress = try await run.overBudget(
                    .importPane(.pressPreviousFoldersMatch)
                ) {
                    try Self.pick(Self.firstPressing, in: run)
                }
                #expect(run.calls(Self.selectCall).isEmpty)
                // The folder's line is the second folder's already.
                try run.press("Reveal in Finder")
                try await run.settled()
                #expect(
                    run.panels.revealed == [ImportPaneFixture.secondKey]
                )

                let overShowing = try await run.overBudget(
                    .importPane(.showTheSecondFoldersResults)
                ) {
                    #expect(run.app.line.handOn(read: lastRead))
                }
                run.app.line.release(call: lastRead)
                #expect(try !run.lists(Self.firstPressing))
                #expect(
                    try run.element(named: "Back", as: .button)?.enabled
                        == true
                )
                Self.oweMatches(
                    PreviewData.searchGroupsManualBridge,
                    of: ImportPaneFixture.secondKey,
                    on: run.app.handle.fakeImport
                )
                try await run.settled("the second folder's matches to list") {
                    try run.lists(secondFoldersPressing)
                }

                // From a draft, Find online has no folder to keep.
                try run.press("Back")
                try await run.settled("the second folder's draft to show") {
                    try run.element(named: "Back", as: .button) == nil
                }
                run.app.line.hold(read: lastRead)
                let overReturning = try await run.overBudget(
                    .importPane(.returnToFindOnlineFromADraft),
                    settling: "the first folder's results to be read",
                    until: { run.calls(reads).count == 3 }
                ) {
                    try HostedInput.click(row: 0, in: table)
                }
                #expect(try !run.lists(secondFoldersPressing))
                #expect(run.app.line.handOn(read: lastRead))
                try await run.settled()
                let over =
                    overLeaving + overPress + overShowing + overReturning
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("Retry asks the failed catalogs once and keeps their line")
    func aRetryKeepsWhatShowsUntilTheReadsAnswer() async throws {
        try await ImportPaneFixture.openInMainWindow(
            candidate: Self.onFindOnline()
        ) { fake in
            fake.candidateSearch.answer.change {
                $0 = { query in
                    FakeCandidateSearch.Answer(
                        head: BridgeTypedSearchHead(
                            query: query,
                            unusableBarcode: nil,
                            status: .failed
                        ),
                        sources: [
                            BridgeSourceSearchEntry(
                                source: .discogs,
                                state: .failed(failure: .network)
                            )
                        ],
                        groups: []
                    )
                }
            }
        } _: { run in
            try await run.withKeyFocus {
                try await ImportPaneLookupTests.listReleases(in: run)
                let retry = try run.control("Retry")

                let over = try await run.overBudget(
                    .importPane(.retryCatalogSearch),
                    settling: "the failed catalogs to be asked again",
                    until: { run.calls(Self.retryCall).count == 1 }
                ) {
                    try HostedInput.click(retry, in: run.window)
                }
                #expect(
                    run.calls(Self.retryCall) == [ImportPaneFixture.encodedKey]
                )
                #expect(try run.element(named: "Retry", as: .button) != nil)

                run.app.handle.fakeImport.candidateSearch.owe(
                    sources: BridgeSearchSources(sources: []),
                    of: ImportPaneFixture.key
                )
                try await run.settled()
                #expect(try run.element(named: "Retry", as: .button) == nil)
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("A step of a pick shows under its row and changes no word")
    func aStepArrivingChangesItsRowsCellsAlone() async throws {
        let line = "Reading the release from Discogs…"
        try await ImportPaneFixture.openInMainWindow(
            candidate: Self.onFindOnline()
        ) { fake in
            Self.answerPicks(on: fake)
        } _: { run in
            try await run.withKeyFocus {
                try await Self.showMatches(in: run)
                run.app.line.hold(call: Self.selectCall)
                try Self.pick(Self.firstPressing, in: run)
                try await run.settled("the pick to be sent") {
                    run.calls(Self.selectCall).count == 1
                }
                let first = try Self.rowWords(Self.firstPressing, in: run)
                let second = try Self.rowWords(Self.secondPressing, in: run)
                let below = try run.textFrame(Self.secondPressing).minY

                let over = try await run.overBudget(
                    .importPane(.showPickStep),
                    settling: "the step to show",
                    until: { try run.lists(line) }
                ) {
                    run.app.handle.fakeImport.owe(
                        applyStep: .readingRelease(catalog: .discogs)
                    )
                }
                #expect(try run.texts().filter { $0.text == line }.count == 1)
                #expect(try run.textFrame(Self.secondPressing).minY > below)
                #expect(
                    try Self.rowWords(Self.firstPressing, in: run) == first
                )
                #expect(
                    try Self.rowWords(Self.secondPressing, in: run) == second
                )
                #expect(run.app.line.handOnHeld(call: Self.selectCall))
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("Find online stands on a card in the release card's place")
    func findOnlineHasACardOfItsOwn() async throws {
        try await ImportPaneFixture.openInMainWindow { _ in
        } _: { run in
            try await run.withKeyFocus {
                let title = try run.control("Album title", as: .textField)
                let release = try Self.card(around: title.frame, in: run)

                let over = try await run.overBudget(
                    .importPane(.openFindOnlineSearch),
                    settling: "Find online to open",
                    until: {
                        try run.element(named: "Back", as: .button) != nil
                    }
                ) {
                    try run.press("Search")
                }
                let back = try run.control("Back")
                let findOnline = try Self.card(around: back.frame, in: run)
                let form = try run.control("Artist", as: .textField)

                #expect(findOnline.origin == release.origin)
                #expect(findOnline.width == release.width)
                #expect(findOnline.contains(form.frame))
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("The folder button reveals the folder its line is about")
    func showInFileManagerSelectsTheRowsFolder() async throws {
        try await ImportPaneFixture.openInMainWindow { fake in
            Self.addSecondFolderOnFindOnline(to: fake)
        } _: { run in
            try await run.withKeyFocus {
                let over = try await run.overBudget(
                    .importPane(.revealFolder),
                    settling: "the folder to be revealed",
                    until: { run.panels.revealed.count == 1 }
                ) {
                    try run.press("Reveal in Finder")
                }
                #expect(run.panels.revealed == [ImportPaneFixture.key])

                try await ImportPaneLookupTests.showSecondFolder(in: run)
                try run.press("Reveal in Finder")
                try await run.settled()
                #expect(
                    run.panels.revealed == [
                        ImportPaneFixture.key,
                        ImportPaneFixture.secondKey,
                    ]
                )
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }
}
