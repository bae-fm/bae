import Foundation

/// The writes a person makes to an artist from its page: its name and
/// picture, and a merge with another artist they say is the same one.
public struct ArtistWrites: Sendable {
    /// Rename an artist and change its picture as `picture` says, in one
    /// write.
    public let edit:
        @Sendable (
            _ artistId: String, _ name: String,
            _ picture: BridgeArtistPictureChange
        ) async throws -> Void
    /// Merge two artists under the name `kept` names.
    public let merge:
        @Sendable (
            _ artistId: String, _ otherArtistId: String, _ kept: BridgeKeptName
        ) async throws -> Void

    public init(
        edit:
            @escaping @Sendable (String, String, BridgeArtistPictureChange)
            async throws -> Void = { _, _, _ in throw StubError.notImplemented
            },
        merge:
            @escaping @Sendable (String, String, BridgeKeptName) async throws
            -> Void = { _, _, _ in throw StubError.notImplemented }
    ) {
        self.edit = edit
        self.merge = merge
    }
}

extension ArtistWrites {
    /// The writes through `handle`.
    static func live(_ handle: any AppHandleProtocol) -> ArtistWrites {
        ArtistWrites(
            edit: {
                try await handle.editArtist(artistId: $0, name: $1, picture: $2)
            },
            merge: {
                try await handle.mergeArtists(
                    artistId: $0,
                    otherArtistId: $1,
                    kept: $2
                )
            }
        )
    }
}
