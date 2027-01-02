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

    /// Lists a second folder on Find online under the fixture's.
    static func addSecondFolderOnFindOnline(to fake: FakeImport) {
        ImportPaneFixture.addSecondFolder(
            to: fake,
            candidate: onFindOnline(
                key: ImportPaneFixture.secondKey,
                title: ImportPaneFixture.secondTitle
            )
        )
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
                hasGroups: false,
                musicbrainzBusy: false
            ),
            of: ImportPaneFixture.key
        )
        try await run.settled("the queued folder to offer Cancel") {
            try run.element(named: "Cancel", as: .button) != nil
        }
    }

    /// Every catalog that the folder's identification asked failed.
    static func showFailedIdentification(in run: HarnessWindow) async throws {
        try await run.settled("Find online to open") {
            run.calls("import.subscribeCandidateRuntime").count == 1
        }
        let failure = BridgeCatalogFailure(
            source: .musicBrainz,
            failure: .timeout
        )
        run.app.handle.fakeImport.candidateSearch.owe(
            runtime: BridgeCandidateRuntimeSnapshot(
                identifyState: .state(
                    state: .failed(
                        run: nil,
                        failureLines: BridgeFailureLines(
                            all: [failure],
                            pickFailures: nil,
                            missingSearches: []
                        ),
                        narrowedOutCount: 0,
                        offersSharedAlbum: false
                    )
                ),
                hasGroups: false,
                musicbrainzBusy: false
            ),
            of: ImportPaneFixture.key
        )
        try await run.settled("the failed identification to offer Retry") {
            try run.element(named: "Retry", as: .button) != nil
        }
    }

    /// Identification finds two pressings of one album for the folder.
    static func showMatches(
        in run: HarnessWindow,
        group: BridgeReleaseGroup = PreviewData.searchGroupExactBridge,
        narrowedOutCount: UInt32 = 0,
        offersSharedAlbum: Bool = false,
        coverFailure: BridgeCoverFailure? = nil
    ) async throws {
        try await run.settled("Find online to open") {
            run.calls("import.subscribeCandidateRuntime").count == 1
        }
        oweMatches(
            [group],
            of: ImportPaneFixture.key,
            on: run.app.handle.fakeImport,
            narrowedOutCount: narrowedOutCount,
            offersSharedAlbum: offersSharedAlbum,
            coverFailure: coverFailure
        )
        try await run.settled("the matches to list") {
            try run.lists(firstPressing)
        }
    }

    /// Makes identification's answer for the folder at `key` the matches
    /// `groups`.
    static func oweMatches(
        _ groups: [BridgeReleaseGroup],
        of key: Data,
        on fake: FakeImport,
        narrowedOutCount: UInt32 = 0,
        offersSharedAlbum: Bool = false,
        coverFailure: BridgeCoverFailure? = nil
    ) {
        fake.candidateSearch.owe(
            runtime: BridgeCandidateRuntimeSnapshot(
                identifyState: .state(
                    state: .found(
                        run: PreviewData.identifyRunFound,
                        trackCount: 10,
                        narrowedOutCount: narrowedOutCount,
                        folderCheck: nil,
                        offersSharedAlbum: offersSharedAlbum,
                        coverFailure: coverFailure
                    )
                ),
                hasGroups: true,
                musicbrainzBusy: false
            ),
            of: key
        )
        fake.candidateSearch.owe(
            matches: BridgeCandidateCards(groups: groups),
            of: key
        )
    }

    /// Core's answer to a pick, which leaves the draft as it is and refuses
    /// the releases whose ids are in `refused`.
    static func answerPicks(
        on fake: FakeImport,
        refusing refused: Set<String> = []
    ) {
        fake.candidates.write.change {
            $0 = { command, candidate in
                guard case .selectRelease(let link) = command else {
                    throw ImportPaneFixture.unexpected(command)
                }
                if refused.contains(link.record.key) {
                    throw BridgeError.Diagnostic(
                        category: .import,
                        detail: "the release could not be read"
                    )
                }
                return candidate
            }
        }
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
