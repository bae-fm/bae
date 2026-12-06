import BaeKit
import Foundation
import Testing

@testable import bae

@MainActor
@Suite("Import candidate selection")
struct DesktopSubscriptionsTests {
    /// The observation over two feeds, one for each read of the candidate.
    @MainActor
    private struct Reads {
        let head = KeyedDetailFeed<BridgeImportCandidateHead, Data>()
        let draft = KeyedDetailFeed<BridgeCandidateDraftPane, Data>()
        let store = ImportStore()

        func observation() -> ImportSelectionObservation {
            ImportSelectionObservation(
                openHead: { head.query() },
                openDraft: { draft.query() },
                importStore: store,
                uiStore: UiStore()
            )
        }

        /// Emit both reads' values for `key`, as core answers a new key.
        func emit(
            key: Data,
            _ reads: MappingFixtures.CandidateReads = MappingFixtures.reads(
                mapping: nil
            )
        ) {
            head.emit(id: key, value: reads.head)
            draft.emit(id: key, value: reads.draft)
        }
    }

    @Test("two reads follow the one selected candidate, and end without one")
    func twoReadsFollowTheSingleSelection() async throws {
        let reads = Reads()
        let observation = reads.observation()

        observation.selectionChanged(single: Data("candidate-a".utf8))
        observation.selectionChanged(single: Data("candidate-b".utf8))
        let keys = [Data("candidate-a".utf8), Data("candidate-b".utf8)]
        #expect(reads.head.opened == 1)
        #expect(reads.draft.opened == 1)
        #expect(reads.head.requested == keys)
        #expect(reads.draft.requested == keys)

        observation.selectionChanged(single: nil)
        try await Wait.until {
            reads.head.isCancelled(read: 0) && reads.draft.isCancelled(read: 0)
        }
        #expect(reads.head.isCancelled(read: 0), "no single selection, no read")
        #expect(
            reads.draft.isCancelled(read: 0),
            "no single selection, no read"
        )
    }

    /// Each of the list's values carries the selection, so the one selected
    /// candidate arrives again with every value the pane's edits cause: the
    /// pane keeps the candidate it shows and the reads behind it.
    @Test("the same selected candidate again keeps the pane's candidate")
    func theSameSelectionAgainKeepsThePane() async throws {
        let key = MappingFixtures.candidateKey
        let reads = Reads()
        let observation = reads.observation()
        observation.selectionChanged(single: key)
        reads.emit(key: key)
        try await Wait.until { reads.store.selectedCandidates[key] != nil }

        observation.selectionChanged(single: key)

        #expect(reads.store.selectedCandidates[key] != nil)
        #expect(reads.head.opened == 1)
        #expect(reads.draft.opened == 1)
        #expect(reads.head.requested == [key])
        #expect(reads.draft.requested == [key])
        #expect(!reads.head.isCancelled(read: 0))
        #expect(!reads.draft.isCancelled(read: 0))
    }

    /// A pick is about a folder. When the read says there is no such folder
    /// any more, there is nothing left for the pick to claim.
    @Test("a folder that is gone cancels the pick made on it")
    func aGoneFolderCancelsThePick() async throws {
        let key = MappingFixtures.candidateKey
        let reads = Reads()
        let observation = reads.observation()

        observation.selectionChanged(single: key)
        reads.emit(key: key)
        try await Wait.until { !reads.store.selectedCandidates.isEmpty }
        _ = try #require(
            reads.store.beginMetadataApplication(
                key: key,
                application: .pick(MappingFixtures.link),
                apply: nil
            )
        )

        reads.head.emit(id: key, value: nil)
        try await Wait.until {
            reads.store.metadataApplicationSession(forKey: key) == nil
        }

        #expect(reads.store.metadataApplicationSession(forKey: key) == nil)
    }

    /// The pane shows a newly selected candidate whole: it draws no part of
    /// it until both reads have returned, and keeps drawing the candidate it
    /// showed until then.
    @Test("a new candidate shows once both of its reads have returned")
    func aNewCandidateShowsOnceBothReadsReturned() async throws {
        let first = Data("candidate-a".utf8)
        let second = Data("candidate-b".utf8)
        let reads = Reads()
        let observation = reads.observation()
        observation.selectionChanged(single: first)
        reads.emit(
            key: first,
            MappingFixtures.reads(mapping: nil, candidateKey: first)
        )
        try await Wait.until { reads.store.selectedCandidates[first] != nil }

        observation.selectionChanged(single: second)
        let arriving = MappingFixtures.reads(mapping: nil, candidateKey: second)
        reads.head.emit(id: second, value: arriving.head)
        // The reader asks for its next value once it has handled this one.
        try await Wait.until { reads.head.asks() >= 3 }
        #expect(
            reads.store.selectedCandidates[second] == nil,
            "the head alone shows nothing of the new candidate"
        )
        #expect(
            reads.store.candidateShown(whileSelecting: second)?.key == first,
            "the pane keeps drawing the candidate it showed"
        )

        reads.draft.emit(id: second, value: arriving.draft)
        try await Wait.until { reads.store.selectedCandidates[second] != nil }

        let shown = try #require(reads.store.selectedCandidates[second])
        #expect(shown.head != nil)
        #expect(shown.draft != nil)
        #expect(
            reads.store.selectedCandidates[first] == nil,
            "the new candidate replaces the old one whole"
        )
        #expect(reads.store.previousCandidate == nil)
    }

    /// After the first values, each read redraws its own part and leaves the
    /// other as it was.
    @Test("a later value of one read changes only its part")
    func aLaterValueOfOneReadChangesOnlyItsPart() async throws {
        let key = MappingFixtures.candidateKey
        let reads = Reads()
        let observation = reads.observation()
        observation.selectionChanged(single: key)
        let before = MappingFixtures.reads(mapping: nil)
        reads.emit(key: key, before)
        try await Wait.until { reads.store.selectedCandidates[key] != nil }

        var retitled = before
        retitled.draft?.metadataDraft.albumTitle = "Retitled"
        reads.draft.emit(id: key, value: retitled.draft)
        try await Wait.until {
            reads.store.selectedCandidates[key]?.draft?.metadataDraft.albumTitle
                == "Retitled"
        }
        #expect(reads.store.selectedCandidates[key]?.head == before.head)

        var skipped = before
        skipped.head.candidate.skipped = true
        reads.head.emit(id: key, value: skipped.head)
        try await Wait.until {
            reads.store.selectedCandidates[key]?.head == skipped.head
        }
        #expect(
            reads.store.selectedCandidates[key]?.draft?.metadataDraft.albumTitle
                == "Retitled"
        )
    }
}
