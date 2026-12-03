import Foundation
import Observation

/// What the sources a person's linked records give the person's editor, and
/// the artists a catalog lists under a name.
public final class PersonSources: Sendable, Observable {
    /// The source menus of the editor of an artist for a library language,
    /// each source's row as it answers.
    public let menus:
        @Sendable (_ artistId: String, _ language: String) async throws
            -> PulledValues<BridgePersonSourceMenus>
    /// The pictures the sources of an artist's linked records show, each
    /// section as its source answers.
    public let pictures:
        @Sendable (_ artistId: String) async throws -> PulledValues<
            BridgePersonSourcePictures
        >
    /// Where a search of the artists `catalog` lists under `name` stands,
    /// from searching to the artists, best match first.
    public let searchCatalog:
        @Sendable (_ catalog: BridgeLookupCatalog, _ name: String) async throws
            -> PulledValues<BridgeCatalogSearchState>
    /// The bytes of the picture a source shows at an address.
    public let pictureBytes: @Sendable (_ url: String) async throws -> Data

    public init(
        menus:
            @escaping @Sendable (String, String) async throws -> PulledValues<
                BridgePersonSourceMenus
            > = { _, _ in fatalError("Person sources are not installed") },
        pictures:
            @escaping @Sendable (String) async throws -> PulledValues<
                BridgePersonSourcePictures
            > = { _ in fatalError("Person sources are not installed") },
        searchCatalog:
            @escaping @Sendable (BridgeLookupCatalog, String) async throws
            -> PulledValues<BridgeCatalogSearchState> = { _, _ in
                throw StubError.notImplemented
            },
        pictureBytes:
            @escaping @Sendable (String) async throws -> Data = { _ in
                throw StubError.notImplemented
            }
    ) {
        self.menus = menus
        self.pictures = pictures
        self.searchCatalog = searchCatalog
        self.pictureBytes = pictureBytes
    }

    /// The reads through `handle`.
    public convenience init(handle: any AppHandleProtocol) {
        self.init(
            menus: { artistId, language in
                PulledValues(
                    try await handle.subscribePersonSourceMenus(
                        artistId: artistId,
                        language: language
                    )
                )
            },
            pictures: { artistId in
                PulledValues(
                    try await handle.subscribePersonSourcePictures(
                        artistId: artistId
                    )
                )
            },
            searchCatalog: {
                PulledValues(
                    try await handle.subscribeCatalogArtistSearch(
                        catalog: $0,
                        name: $1
                    )
                )
            },
            pictureBytes: { try await handle.sourcePictureBytes(url: $0) }
        )
    }
}

#if DEBUG
    extension PersonSources {
        /// Sources over fixed values, for shots and tests: the editor's menus
        /// are `menus`, the pictures sheet's sections `pictures`, a catalog
        /// search stands at `search`, and `bytes` gives the bytes of a source picture.
        public static func fixed(
            menus: BridgePersonSourceMenus = BridgePersonSourceMenus(
                name: BridgeFieldMenu(rows: [], unreachable: []),
                bio: BridgeFieldMenu(rows: [], unreachable: []),
                links: BridgeFieldMenu(rows: [], unreachable: [])
            ),
            pictures: BridgePersonSourcePictures = BridgePersonSourcePictures(
                sections: [],
                unreachable: []
            ),
            search: BridgeCatalogSearchState = .searching,
            bytes: @escaping @Sendable (String) throws -> Data = { _ in Data() }
        ) -> PersonSources {
            PersonSources(
                menus: { _, _ in .fixed(menus) },
                pictures: { _ in .fixed(pictures) },
                searchCatalog: { _, _ in .fixed(search) },
                pictureBytes: { try bytes($0) }
            )
        }
    }
#endif
