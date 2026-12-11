import AppKit
import BaeKit
import BaeKitServices
import BaeKitStore
import SwiftUI
import Testing

@testable import AlbumPage
@testable import MacServices
@testable import ShotsHarness
@testable import StorageCells
@testable import baeAppTestSupport
@testable import baeTestSupport

@MainActor
struct ReleaseStorageSheetTests {
    /// The storage reads are the test's own, since the core cannot be made to
    /// read a release as uploading on demand and the fixture library is never
    /// written to: the other stores are the app's.
    ///
    /// The sheet's band follows its live read, so a storage action's result
    /// shows while the sheet stays open: here the release it opened on at
    /// rest on this Mac is read again uploading, and
    /// the band draws the upload's pill with its native fill. The band's
    /// words for each state are the `release-storage-sheet` shot's.
    @Test("The Storage sheet shows its band as its read gives it now")
    func theSheetFollowsItsBandsRead() async throws {
        let album = try #require(PreviewData.albumDetails["a-01"])
        let releaseId = album.album.primaryReleaseId
        var resting = BridgeReleaseStorageBand.resting
        resting.storageActions = [.upload]
        var uploading = resting
        uploading.storageActions = []
        uploading.transitioning = true
        uploading.upload = BridgeReleaseUpload(
            progress: BridgeUploadProgress(
                queued: 0,
                uploading: 1,
                activity: .uploading
            ),
            summary: [],
            missing: nil
        )
        let (reads, deliver) = AsyncStream.makeStream(
            of: BridgeReleaseStorageBand.self
        )
        let delivered = Delivered(releaseId: releaseId, reads)
        let storageReads = StorageReads(
            releaseStorageBand: {
                DetailQuery(
                    setId: { _ in },
                    values: PulledValues(read: { try await delivered.next() })
                )
            },
            releaseFiles: { .fixed([], answers: UnansweredCount()) }
        )
        let size = NSSize(width: 640, height: 600)
        try await HostedInApp.hosting(
            ReleaseStorageSheet(
                releaseId: releaseId,
                albumTitle: "Low Tide Hours",
                asksBeforeUnpinning: true,
                onAction: { _ in },
                onUnpinConfirmed: { _ in },
                onCancelPin: {},
                onExport: {},
                onSaveAs: {},
                onDone: {}
            )
            .environment(storageReads)
            .frame(width: size.width, height: size.height),
            size: size
        ) { _, host in
            deliver.yield(resting)
            try await SnapshotTestSupport.settle(host)
            #expect(uploadFills(in: host) == 0)
            deliver.yield(uploading)
            try await Wait.untilLaidOut(host) { uploadFills(in: host) == 1 }
        }
    }

    /// The native fills the band's pill draws for a transfer.
    private func uploadFills(in host: NSView) -> Int {
        SnapshotTestSupport.descendants(of: host)
            .filter { $0 is ChipFillNSView }
            .count
    }

    /// The bands a test hands its read of `releaseId`, one per delivery.
    private final class Delivered: @unchecked Sendable {
        private let releaseId: String
        private var iterator:
            AsyncStream<BridgeReleaseStorageBand>.AsyncIterator

        init(
            releaseId: String,
            _ stream: AsyncStream<BridgeReleaseStorageBand>
        ) {
            self.releaseId = releaseId
            iterator = stream.makeAsyncIterator()
        }

        func next() async throws -> DetailDelivery<BridgeReleaseStorageBand> {
            guard let band = await iterator.next() else {
                throw CancellationError()
            }
            return DetailDelivery(id: releaseId, value: band)
        }
    }
}
