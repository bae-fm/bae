import BaeKit
import Foundation
import Testing

@testable import BaeKitTests
@testable import MacServices
@testable import ShotsHarness
@testable import baeTestSupport

@MainActor
@Suite("Skipped folder selection")
struct InvalidCandidateSelectionTests {
    /// The observation over three feeds, one for each read of the folder.
    @MainActor
    private struct Reads {
        let head = KeyedDetailFeed<BridgeInvalidCandidate, Data>()
        let images = KeyedDetailFeed<BridgeCandidateImages, Data>()
        let files = KeyedDetailFeed<BridgeInvalidCandidateFiles, Data>()
        let store = ImportStore()

        func observation() -> InvalidCandidateSelectionObservation {
            InvalidCandidateSelectionObservation(
                queries: InvalidCandidateQueries(
                    head: { head.query() },
                    images: { images.query() },
                    files: { files.query() }
                ),
                importStore: store,
                uiStore: UiStore()
            )
        }
    }

    private static let first = PreviewData.invalidCandidates[0]
    private static let second = PreviewData.invalidCandidates[1]

    @Test("the reads follow the one selected folder, and end without one")
    func theReadsFollowTheSelection() async throws {
        let reads = Reads()
        let observation = reads.observation()

        observation.selectionChanged(key: Self.first.candidateKey)
        observation.selectionChanged(key: Self.second.candidateKey)
        let keys = [Self.first.candidateKey, Self.second.candidateKey]
        let opened: [Int] = [
            reads.head.opened, reads.images.opened, reads.files.opened,
        ]
        #expect(opened == [1, 1, 1])
        #expect(reads.head.requested == keys)
        #expect(reads.images.requested == keys)
        #expect(reads.files.requested == keys)

        observation.selectionChanged(key: nil)
        try await Wait.until {
            reads.head.isCancelled(read: 0) && reads.images.isCancelled(read: 0)
                && reads.files.isCancelled(read: 0)
        }
        #expect(reads.store.selectedInvalidCandidates.isEmpty)
    }

    /// The pane shows a newly selected folder whole: it draws no part of it
    /// until the three reads have returned, and keeps drawing the folder it
    /// showed until then.
    @Test("a new folder shows once its three reads have returned")
    func aNewFolderShowsOnceAllReadsReturned() async throws {
        let reads = Reads()
        let observation = reads.observation()
        let firstKey = Self.first.candidateKey
        let secondKey = Self.second.candidateKey
        observation.selectionChanged(key: firstKey)
        reads.head.emit(id: firstKey, value: Self.first)
        reads.images.emit(id: firstKey, value: nil)
        reads.files.emit(id: firstKey, value: nil)
        try await Wait.until {
            reads.store.selectedInvalidCandidates[firstKey] != nil
        }

        observation.selectionChanged(key: secondKey)
        reads.head.emit(id: secondKey, value: Self.second)
        // The reader asks for its next value once it has handled this one.
        try await Wait.until { reads.head.asks() >= 3 }
        #expect(reads.store.selectedInvalidCandidates[secondKey] == nil)
        #expect(
            reads.store.invalidCandidateShown(whileSelecting: secondKey)?
                .head
                == Self.first,
            "the pane keeps drawing the folder it showed"
        )

        reads.images.emit(
            id: secondKey,
            value: BridgeCandidateImages(images: [])
        )
        try await Wait.until { reads.images.asks() >= 3 }
        #expect(reads.store.selectedInvalidCandidates[secondKey] == nil)

        reads.files.emit(id: secondKey, value: nil)
        try await Wait.until {
            reads.store.selectedInvalidCandidates[secondKey] != nil
        }
        #expect(reads.store.selectedInvalidCandidates[firstKey] == nil)
        #expect(
            reads.store.invalidCandidateShown(whileSelecting: firstKey) == nil
        )
    }

    @Test("a later value of one read changes only its part")
    func aLaterValueOfOneReadChangesOnlyItsPart() async throws {
        let reads = Reads()
        let observation = reads.observation()
        let key = Self.first.candidateKey
        observation.selectionChanged(key: key)
        reads.head.emit(id: key, value: Self.first)
        reads.images.emit(id: key, value: nil)
        reads.files.emit(id: key, value: nil)
        try await Wait.until {
            reads.store.selectedInvalidCandidates[key] != nil
        }

        let files = BridgeInvalidCandidateFiles(files: [])
        reads.files.emit(id: key, value: files)
        try await Wait.until {
            reads.store.selectedInvalidCandidates[key]?.fileRead == files
        }
        #expect(reads.store.selectedInvalidCandidates[key]?.head == Self.first)
        #expect(reads.store.selectedInvalidCandidates[key]?.imageRead == nil)
    }

    /// A folder that stops failing validation has no head, and the pane draws
    /// none. When it fails again under the same key, it is drawn again.
    @Test("a folder that fails again under its key is drawn again")
    func aFolderThatFailsAgainIsDrawnAgain() async throws {
        let reads = Reads()
        let observation = reads.observation()
        let key = Self.first.candidateKey
        observation.selectionChanged(key: key)
        reads.head.emit(id: key, value: Self.first)
        reads.images.emit(id: key, value: nil)
        reads.files.emit(id: key, value: nil)
        try await Wait.until {
            reads.store.selectedInvalidCandidates[key] != nil
        }

        reads.head.emit(id: key, value: nil)
        try await Wait.until {
            reads.store.selectedInvalidCandidates.isEmpty
        }
        #expect(reads.store.invalidCandidateShown(whileSelecting: key) == nil)
        reads.head.emit(id: key, value: Self.second)
        try await Wait.until {
            reads.store.selectedInvalidCandidates[key]?.head == Self.second
        }
        #expect(reads.store.selectedInvalidCandidates[key]?.head == Self.second)
    }
}
