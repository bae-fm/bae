import BaeKit
import BaeKitStore
import Foundation

extension ImageStore {
    /// The store that reads its pictures through core's `handle`.
    public convenience init(
        handle: any AppHandleProtocol,
        unanswered: UnansweredCount? = nil
    ) {
        self.init(
            fetchLibraryImageBytes: {
                try await handle.fetchLibraryImageBytes(
                    image: $0,
                    slot: $1
                )
            },
            fetchReleaseImageBytes: {
                try await handle.fetchReleaseImageBytes(
                    releaseId: $0,
                    source: $1,
                    slot: $2
                )
            },
            fetchRemoteImage: Self.remoteImages(handle),
            fetchPicture: Self.pictures(handle),
            fetchAvatarBytes: {
                try await handle.settings().avatar(member: $0).map { Data($0) }
            },
            fetchCatalogCover: {
                try await handle.people().fetchCatalogCoverBytes(url: $0)
            },
            fetchSourcePicture: {
                try await handle.people().sourcePictureBytes(url: $0)
            },
            fetchPictureTiles: {
                try await handle.pictureTiles(source: $0)
            },
            fetchPictureTile: {
                Data(
                    try await handle.pictureTile(
                        source: $0,
                        level: $1,
                        x: $2,
                        y: $3
                    )
                )
            },
            feedPictureRead: { source, slot, share, bugReporter in
                share.feedPictureRead(
                    of: source,
                    slot: slot,
                    from: handle,
                    bugReporter: bugReporter
                )
            },
            unanswered: unanswered
        )
    }

    // Provider art and an import candidate's pictures are the desktop's: a
    // phone's bindings hold neither fetch, and no phone screen draws either.
    #if os(macOS)
        /// Provider art's bytes, fetched through `handle`.
        private static func remoteImages(
            _ handle: any AppHandleProtocol
        )
            -> @Sendable (BridgeRemoteImageSet, BridgePictureSlot) async throws
            -> Data?
        {
            {
                guard
                    let bytes = try await handle.import()
                        .fetchRemoteImageBytes(
                            image: $0,
                            slot: $1
                        )
                else {
                    return nil
                }
                return Data(bytes)
            }
        }

        /// An import candidate's picture's bytes, read through `handle`.
        private static func pictures(
            _ handle: any AppHandleProtocol
        )
            -> @Sendable (
                BridgeCoverImageSource, BridgePictureSlot,
                BridgePictureTurnSignal
            )
            async throws -> Data
        {
            {
                Data(
                    try await handle.import()
                        .picture(
                            source: $0,
                            slot: $1,
                            turn: $2
                        )
                )
            }
        }
    #else
        private static func remoteImages(
            _: any AppHandleProtocol
        )
            -> @Sendable (BridgeRemoteImageSet, BridgePictureSlot) async throws
            -> Data?
        {
            { _, _ in throw ImageStoreUnavailable() }
        }

        private static func pictures(
            _: any AppHandleProtocol
        )
            -> @Sendable (
                BridgeCoverImageSource, BridgePictureSlot,
                BridgePictureTurnSignal
            )
            async throws -> Data
        {
            { _, _, _ in throw ImageStoreUnavailable() }
        }
    #endif
}
