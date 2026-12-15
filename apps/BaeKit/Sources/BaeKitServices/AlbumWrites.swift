import BaeKit
import Foundation

/// The writes a person makes from an album's page or the library grid: a
/// rating or a heart on an album or one of its tracks, the album's primary
/// release, and the album's deletion.
public struct AlbumWrites: Sendable {
    /// Give an album or a track of this device's person these stars, or clear
    /// their rating with none.
    public let setRating:
        @Sendable (_ target: BridgeRatingTarget, _ stars: BridgeStars?)
            async throws -> Void
    /// Turn this device's person's heart on an album or a track on or off.
    public let setHearted:
        @Sendable (_ target: BridgeRatingTarget, _ hearted: Bool)
            async throws -> Void
    /// Delete an album: every release it holds and what each owns.
    public let deleteAlbum: @Sendable (_ albumId: String) async throws -> Void
    /// Make `releaseId` the album's primary release.
    public let setPrimaryRelease:
        @Sendable (_ albumId: String, _ releaseId: String) async throws -> Void

    public init(
        setRating:
            @escaping @Sendable (BridgeRatingTarget, BridgeStars?) async throws
            -> Void = { _, _ in throw StubError.notImplemented },
        setHearted:
            @escaping @Sendable (BridgeRatingTarget, Bool) async throws
            -> Void = { _, _ in throw StubError.notImplemented },
        deleteAlbum: @escaping @Sendable (String) async throws -> Void = {
            _ in throw StubError.notImplemented
        },
        setPrimaryRelease:
            @escaping @Sendable (String, String) async throws -> Void = {
                _,
                _ in throw StubError.notImplemented
            }
    ) {
        self.setRating = setRating
        self.setHearted = setHearted
        self.deleteAlbum = deleteAlbum
        self.setPrimaryRelease = setPrimaryRelease
    }
}

extension AlbumWrites {
    /// The writes through `handle`.
    static func live(_ handle: any AppHandleProtocol) -> AlbumWrites {
        AlbumWrites(
            setRating: {
                try await handle.settings().setRating(target: $0, stars: $1)
            },
            setHearted: {
                try await handle.settings().setHearted(target: $0, hearted: $1)
            },
            deleteAlbum: { try await handle.albums().deleteAlbum(albumId: $0) },
            setPrimaryRelease: {
                try await handle.albums()
                    .setPrimaryRelease(albumId: $0, releaseId: $1)
            }
        )
    }
}
