import BaeKit

@testable import bae

/// What a release editor shows beside its form in previews, shots and tests:
/// each part core reads with a query of its own, and what the form answers on
/// its own.
struct PreviewReleaseParts: Sendable {
    var cover: BridgeImageRef?
    var sourceAudio: BridgeSourceAudioSummary?
    var images: [BridgeReleaseImage]?
    var sides: [BridgeTrackTableSide]?
    var files: [BridgeMappingFileRow]?
    var album: BridgeDraftAlbum
    var records: [BridgeReleaseRecord]?
    var pressingOffers: BridgePressingOffers
    var albumPeople: BridgeArtistField?
    var changed: Bool
    var filesToRead: [String]?
    var invalid: BridgeValidationReason?

    /// What the form answers on its own.
    var facts: ReleaseFormFacts {
        ReleaseFormFacts(
            changed: changed,
            invalid: invalid,
            pressingOffers: pressingOffers
        )
    }

    /// The head's value.
    var head: BridgeReleaseEditHead {
        BridgeReleaseEditHead(
            cover: cover,
            sourceAudio: sourceAudio,
            records: records
        )
    }
}

/// A part's values as its read pulls them: the latest value not yet pulled,
/// if there is one; otherwise the next value sent.
actor PreviewPartFeed<Value: Sendable> {
    /// Zero or one value: the one the read has not pulled yet.
    private var unsent: [Value]
    private var waiting: CheckedContinuation<Value, any Error>?

    init(_ first: Value) {
        unsent = [first]
    }

    func send(_ value: Value) {
        if let waiting {
            self.waiting = nil
            waiting.resume(returning: value)
        }
        else {
            unsent = [value]
        }
    }

    nonisolated func values() -> PulledValues<Value> {
        PulledValues(read: { try await self.next() })
    }

    /// When a task cancels a pull while it waits, `next()` throws
    /// `CancellationError`.
    private func next() async throws -> Value {
        if let value = unsent.first {
            unsent = []
            return value
        }
        return try await withTaskCancellationHandler {
            try await withCheckedThrowingContinuation { waiting = $0 }
        } onCancel: {
            Task { await self.endWait() }
        }
    }

    private func endWait() {
        waiting?.resume(throwing: CancellationError())
        waiting = nil
    }
}

/// One feed for each part of a release editor.
final class PreviewReleasePartFeeds: Sendable {
    private let head: PreviewPartFeed<BridgeReleaseEditHead?>
    private let albumArtists: PreviewPartFeed<BridgeArtistField?>
    private let tracks: PreviewPartFeed<[BridgeTrackTableSide]?>
    private let files: PreviewPartFeed<[BridgeMappingFileRow]?>
    private let images: PreviewPartFeed<[BridgeReleaseImage]?>
    private let filedAlbum: PreviewPartFeed<BridgeDraftAlbum?>
    private let filesToRead: PreviewPartFeed<[String]?>

    init(_ parts: PreviewReleaseParts) {
        head = PreviewPartFeed(parts.head)
        albumArtists = PreviewPartFeed(parts.albumPeople)
        tracks = PreviewPartFeed(parts.sides)
        files = PreviewPartFeed(parts.files)
        images = PreviewPartFeed(parts.images)
        filedAlbum = PreviewPartFeed(parts.album)
        filesToRead = PreviewPartFeed(parts.filesToRead)
    }

    /// Send every part as `parts` has it.
    func send(_ parts: PreviewReleaseParts) async {
        await head.send(parts.head)
        await albumArtists.send(parts.albumPeople)
        await tracks.send(parts.sides)
        await files.send(parts.files)
        await images.send(parts.images)
        await filedAlbum.send(parts.album)
        await filesToRead.send(parts.filesToRead)
    }

    func reads() -> ReleaseEditPartReads {
        ReleaseEditPartReads(
            head: head.values(),
            albumArtists: albumArtists.values(),
            tracks: tracks.values(),
            files: files.values(),
            images: images.values(),
            filedAlbum: filedAlbum.values(),
            filesToRead: filesToRead.values()
        )
    }
}
