import BaeKit
import Testing

@testable import MacServices
@testable import baeTestSupport

/// Picking a pressing is a decision about one folder. The store holds it under
/// that folder's key, so looking at another candidate — or at none — neither
/// cancels the read nor loses where it lands.
@MainActor
@Suite("A pick outlives the selection")
struct ImportStorePickTests {
    private static let key = MappingFixtures.candidateKey
    private static let audio = "scanned-audio-a"

    @Test("deselecting the candidate leaves its pick in flight")
    func deselectingLeavesThePickInFlight() throws {
        let store = pickingStore()
        let session = try #require(beginPick(on: store))

        store.selectedCandidates.removeValue(forKey: Self.key)

        #expect(store.metadataApplicationSession(forKey: Self.key) === session)
        #expect(
            store.loadingPick(forKey: Self.key)?.pressing
                == MappingFixtures.link.record
        )
    }

    @Test("re-reading the same folder finds the pick still in flight")
    func reReadingFindsThePickInFlight() throws {
        let store = pickingStore()
        let session = try #require(beginPick(on: store))
        store.selectedCandidates.removeValue(forKey: Self.key)

        store.showCandidate(key: Self.key, reads: read())

        #expect(store.metadataApplicationSession(forKey: Self.key) === session)
    }

    @Test("a pick that lands with nothing selected ends without a pane move")
    func landingWithNothingSelectedEnds() async throws {
        let store = pickingStore()
        let session = try #require(beginPick(on: store))
        store.selectedCandidates.removeValue(forKey: Self.key)

        store.metadataApplicationSucceeded(key: Self.key, session: session)

        #expect(store.candidate(forKey: Self.key) == nil)
        #expect(store.metadataApplicationSession(forKey: Self.key) == nil)
        #expect(store.loadingPick(forKey: Self.key) == nil)
    }

    @Test("a pick that fails with nothing selected keeps its pressing's line")
    func failingWithNothingSelectedKeepsItsLine() throws {
        let store = pickingStore()
        let session = try #require(beginPick(on: store))
        store.selectedCandidates.removeValue(forKey: Self.key)

        store.metadataApplicationFailed(
            key: Self.key,
            session: session,
            error: DisplayError(line: "Release details unavailable")
        )

        #expect(store.metadataApplicationSession(forKey: Self.key) == nil)
        #expect(
            store.releaseSelectionFailure(forKey: Self.key)?.release.key
                == MappingFixtures.releaseId
        )
    }

    @Test(
        "audio that changed under the pick cancels it",
        arguments: [
            MetadataApplication.pick(MappingFixtures.link),
            .keepOwnDraft,
            .linkSharedAlbum,
        ]
    )
    func changedAudioCancelsThePick(application: MetadataApplication) throws {
        let store = pickingStore()
        _ = try #require(beginPick(on: store, of: application))

        store.showCandidate(
            key: Self.key,
            reads: read(audio: "scanned-audio-b")
        )

        #expect(store.metadataApplicationSession(forKey: Self.key) == nil)
    }

    @Test("the candidate leaving the list cancels its pick")
    func aRemovedCandidateCancelsThePick() throws {
        let store = pickingStore()
        _ = try #require(beginPick(on: store))

        store.cancelMetadataApplication(forKey: Self.key)

        #expect(store.metadataApplicationSession(forKey: Self.key) == nil)
    }

    private func pickingStore() -> ImportStore {
        let store = ImportStore()
        store.showCandidate(key: Self.key, reads: read())
        return store
    }

    private func beginPick(
        on store: ImportStore,
        of application: MetadataApplication = .pick(MappingFixtures.link)
    ) -> CandidateMetadataApplicationSession? {
        store.beginMetadataApplication(
            key: Self.key,
            application: application,
            apply: nil
        )
    }

    private func read(
        audio: String = ImportStorePickTests.audio
    ) -> MappingFixtures.CandidateReads {
        MappingFixtures.reads(mapping: nil, audioIdentity: audio)
    }
}
