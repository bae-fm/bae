import BaeKit
import BaeKitStore
import Foundation
import Observation

/// What the sources a person's linked records give the person's editor, the
/// artists a catalog lists under a name, and the people the catalogs find for
/// a name typed into an artist picker.
public final class PersonSources: Sendable, Observable {
    /// The source menus of the editor of an artist for a library language or the library’s first when nil,
    /// each source's row as it answers.
    public let menus:
        @Sendable (_ personId: String, _ language: String?) async throws
            -> PulledValues<BridgePersonSourceMenus>
    /// The pictures the sources of an artist's linked records show, each
    /// section as its source answers.
    public let pictures:
        @Sendable (_ personId: String) async throws -> PulledValues<
            BridgePersonSourcePictures
        >
    /// The pictures the lightbox over an artist's page shows: the kept ones,
    /// then each source's as it answers.
    public let gallery:
        @Sendable (_ personId: String) async throws -> PulledValues<
            BridgePersonGallery
        >
    /// Where a search of the artists `catalog` lists under `name` stands,
    /// from searching to the artists, best match first.
    public let searchCatalog:
        @Sendable (_ catalog: BridgeLookupCatalog, _ name: String) async throws
            -> PulledValues<BridgeCatalogSearchState>
    /// Where the catalogs' search for the people listed under `name` stands,
    /// from searching to the people the library doesn't hold.
    public let catalogPeople:
        @Sendable (_ name: String) async throws -> PulledValues<
            BridgeCatalogPeopleState
        >
    /// The bytes of the picture a source shows at an address.
    public let pictureBytes: @Sendable (_ url: String) async throws -> Data

    public init(
        menus:
            @escaping @Sendable (String, String?) async throws -> PulledValues<
                BridgePersonSourceMenus
            > = { _, _ in fatalError("Person sources are not installed") },
        pictures:
            @escaping @Sendable (String) async throws -> PulledValues<
                BridgePersonSourcePictures
            > = { _ in fatalError("Person sources are not installed") },
        gallery:
            @escaping @Sendable (String) async throws -> PulledValues<
                BridgePersonGallery
            > = { _ in fatalError("Person sources are not installed") },
        searchCatalog:
            @escaping @Sendable (BridgeLookupCatalog, String) async throws
            -> PulledValues<BridgeCatalogSearchState> = { _, _ in
                throw StubError.notImplemented
            },
        catalogPeople:
            @escaping @Sendable (String) async throws -> PulledValues<
                BridgeCatalogPeopleState
            > = { _ in throw StubError.notImplemented },
        pictureBytes:
            @escaping @Sendable (String) async throws -> Data = { _ in
                throw StubError.notImplemented
            }
    ) {
        self.menus = menus
        self.pictures = pictures
        self.gallery = gallery
        self.searchCatalog = searchCatalog
        self.catalogPeople = catalogPeople
        self.pictureBytes = pictureBytes
    }

    /// The reads through `handle`.
    public convenience init(
        handle: any AppHandleProtocol,
        unanswered: UnansweredCount?
    ) {
        self.init(
            menus: { personId, language in
                PulledValues(
                    try await handle.people()
                        .subscribePersonSourceMenus(
                            personId: personId,
                            language: language
                        ),
                    unanswered: unanswered
                )
            },
            pictures: { personId in
                PulledValues(
                    try await handle.people()
                        .subscribePersonSourcePictures(
                            personId: personId
                        ),
                    unanswered: unanswered
                )
            },
            gallery: { personId in
                PulledValues(
                    try await handle.people()
                        .subscribePersonGallery(personId: personId),
                    unanswered: unanswered
                )
            },
            searchCatalog: {
                PulledValues(
                    try await handle.people()
                        .subscribeCatalogArtistSearch(
                            catalog: $0,
                            name: $1
                        ),
                    unanswered: unanswered
                )
            },
            catalogPeople: {
                PulledValues(
                    try await handle.people().subscribeCatalogPeople(name: $0),
                    unanswered: unanswered
                )
            },
            pictureBytes: {
                try await handle.people().sourcePictureBytes(url: $0)
            }
        )
    }
}

#if DEBUG
    extension PersonSources {
        /// Sources over fixed values, for shots and tests: the editor's menus
        /// are `menus`, the pictures sheet's sections `pictures`, a catalog
        /// search stands at `search`, and `bytes` gives the bytes of a source
        /// picture.
        public static func fixed(
            menus: BridgePersonSourceMenus,
            pictures: BridgePersonSourcePictures,
            search: BridgeCatalogSearchState,
            bytes: @escaping @Sendable (String) throws -> Data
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
