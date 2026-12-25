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

extension FindOnlineCommandTests {
    // MARK: - The folders

    /// A folder whose pane was left on Find online.
    static func onFindOnline(
        key: Data = ImportPaneFixture.key,
        title: String = ImportPaneFixture.title
    ) -> FakeImportCandidates.Candidate {
        FakeImportCandidates.Candidate(
            MappingFixtures.reads(
                mapping: nil,
                presentation: .findOnline,
                candidateKey: key,
                folderName: title
            )
        )
    }

    /// The same, waiting on the person to say which of two releases it is.
    static func waiting() -> FakeImportCandidates.Candidate {
        var candidate = onFindOnline()
        candidate.head.live.needsYou = .matches(count: 2)
        return candidate
    }

    /// The fixture's folder and a second one on Find online, either of which
    /// the list selects alone.
    static func addSecondFolder(to fake: FakeImport) {
        let rows = [
            ImportListFixture.item(ImportPaneFixture.title),
            ImportListFixture.item(otherTitle),
        ]
        fake.list.fixture.change {
            $0 = ImportPaneFixture.fixture(rows: rows)
        }
        fake.list.selectionSummary.change {
            $0 = { keys in
                .init(count: 1, single: .candidate(key: keys[0]), offers: [])
            }
        }
        let other = onFindOnline(key: otherKey, title: otherTitle)
        fake.candidates.candidates.change { $0[otherKey] = other }
    }

    /// Selects the second folder's row and returns once its pane shows.
    static func selectOtherFolder(in run: HarnessWindow) async throws {
        let table = try ImportListFixture.table(in: run)
        try HostedInput.click(row: 1, in: table)
        try await run.settled("the other folder's pane to show") {
            run.calls("importCandidateLeftOut.setId").last
                == otherKey.base64EncodedString()
        }
    }

    // MARK: - Identification

    /// Puts the folder on the identification queue.
    static func showQueued(in run: HarnessWindow) async throws {
        try await run.settled("Find online to open") {
            run.calls("import.subscribeCandidateRuntime").count == 1
        }
        run.app.handle.fakeImport.candidateSearch.owe(
            runtime: BridgeCandidateRuntimeSnapshot(
                identifyState: .queued,
                hasGroups: false
            ),
            of: ImportPaneFixture.key
        )
        try await run.settled("the queued folder to offer Cancel") {
            try run.element(named: "Cancel", as: .button) != nil
        }
    }

    /// Identification finds two pressings of one album for the folder.
    static func showMatches(
        in run: HarnessWindow,
        offersSharedAlbum: Bool = false
    ) async throws {
        try await run.settled("Find online to open") {
            run.calls("import.subscribeCandidateRuntime").count == 1
        }
        let search = run.app.handle.fakeImport.candidateSearch
        search.owe(
            runtime: BridgeCandidateRuntimeSnapshot(
                identifyState: .state(
                    state: .found(
                        run: PreviewData.identifyRunFound,
                        trackCount: 10,
                        narrowedOutCount: 0,
                        folderCheck: nil,
                        offersSharedAlbum: offersSharedAlbum
                    )
                ),
                hasGroups: true
            ),
            of: ImportPaneFixture.key
        )
        search.owe(
            matches: BridgeCandidateCards(
                groups: [PreviewData.searchGroupExactBridge]
            ),
            of: ImportPaneFixture.key
        )
        try await run.settled("the matches to list") {
            try run.lists(firstPressing)
        }
    }

    /// Core's answer to a pick, which leaves the draft as it is and refuses
    /// the release whose id is `refused`.
    static func answerPicks(
        on fake: FakeImport,
        refusing refused: String? = nil
    ) {
        fake.candidates.write.change {
            $0 = { command, candidate in
                guard case .selectRelease(let link) = command else {
                    throw ImportPaneFixture.unexpected(command)
                }
                if link.record.key == refused {
                    throw BridgeError.Diagnostic(
                        category: .import,
                        detail: "the release could not be read"
                    )
                }
                return candidate
            }
        }
    }

    static func pick(
        _ catalogNumber: String,
        in run: HarnessWindow
    ) throws {
        try HostedInput.click(
            try ImportPaneLookupTests.pressing(catalogNumber, in: run),
            in: run.window
        )
    }

    /// The frame, from the window's top left, of the card around `part`: the
    /// layer with a card's corner radius that contains it.
    static func card(
        around part: CGRect,
        in run: HarnessWindow
    ) throws -> CGRect {
        let root = try #require(run.window.contentView?.layer)
        var cards: [CGRect] = []
        var layers = [root]
        while let layer = layers.popLast() {
            if layer.cornerRadius == ThemeRadius.card {
                cards.append(layer.convert(layer.bounds, to: root))
            }
            layers += layer.sublayers ?? []
        }
        return try #require(
            cards.first { $0.contains(part) },
            "no card around \(part): \(cards)"
        )
    }

    /// One text of a pressing's row, with where it starts and how wide it is.
    struct Word: Equatable {
        let text: String
        let x: CGFloat
        let width: CGFloat
    }

    /// The texts on the line of the row whose catalog number is `number`.
    static func rowWords(
        _ number: String,
        in run: HarnessWindow
    ) throws -> [Word] {
        let row = try run.textFrame(number)
        // The list beside the pane has texts on the same line.
        let pane = try card(around: row, in: run)
        return try run.texts()
            .filter {
                row.minY..<row.maxY ~= $0.frame.midY && pane.contains($0.frame)
            }
            .map {
                Word(text: $0.text, x: $0.frame.minX, width: $0.frame.width)
            }
    }

    // MARK: - Answers

    static func formSearchButton(in run: HarnessWindow) throws
        -> AccessibilityTree.Node
    {
        try #require(
            try run.elements(of: .button)
                .last { run.names($0).contains("Search") && $0.enabled }
        )
    }

    /// Checks that the alert says why core refused, and closes it.
    static func dismissRefusal(in run: HarnessWindow) async throws {
        let alert = try #require(run.window.attachedSheet)
        #expect(try run.alertWords(in: alert).contains { $0.contains(cause) })
        try await ImportPaneLookupTests.dismissAlert(in: run)
    }

    static func expectDraft(in run: HarnessWindow) throws {
        #expect(try run.element(named: "Back", as: .button) == nil)
        #expect(
            try run.element(named: "Album title", as: .textField) != nil
        )
    }

    /// Presses `button` on a folder that waits on the person, which sends
    /// `call` once and then shows the draft.
    static func checkAnswersWithTheDraft(
        _ button: String,
        call: String,
        budget: ImportPaneInteraction
    ) async throws {
        try await ImportPaneFixture.openInMainWindow(candidate: waiting()) {
            fake in
            fake.candidates.write.change { $0 = { _, candidate in candidate } }
        } _: { run in
            try await run.withKeyFocus {
                try await showMatches(in: run, offersSharedAlbum: true)
                let answer = try run.control(button)

                let over = try await run.overBudget(
                    .importPane(budget),
                    settling: "the draft to show",
                    until: {
                        try run.calls(call).count == 1
                            && run.element(named: "Back", as: .button) == nil
                    }
                ) {
                    try HostedInput.click(answer, in: run.window)
                }
                #expect(run.calls(call) == [ImportPaneFixture.encodedKey])
                #expect(run.window.attachedSheet == nil)
                try expectDraft(in: run)
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }
}
