import Foundation
import Observation

/// What the sources a person's linked records lead to say of them, and the
/// artists a catalog lists under a name, which the person editor reads.
public final class PersonSources: Sendable, Observable {
    /// What each source says of an artist as it answers, with its bios in
    /// each of the library's languages.
    public let sources:
        @Sendable (_ artistId: String) async throws
            -> PulledValues<BridgePersonSources>
    /// The artists `catalog` lists under `name`, best match first.
    public let searchCatalog:
        @Sendable (_ catalog: BridgeLookupCatalog, _ name: String) async throws
            -> [BridgeCatalogArtistMatch]

    public init(
        sources:
            @escaping @Sendable (String) async throws -> PulledValues<
                BridgePersonSources
            > = { _ in fatalError("Person sources are not installed") },
        searchCatalog:
            @escaping @Sendable (BridgeLookupCatalog, String) async throws
            -> [BridgeCatalogArtistMatch] = { _, _ in
                throw StubError.notImplemented
            }
    ) {
        self.sources = sources
        self.searchCatalog = searchCatalog
    }

    /// The reads through `handle`.
    public convenience init(handle: any AppHandleProtocol) {
        self.init(
            sources: { artistId in
                PulledValues(
                    try await handle.subscribePersonSources(
                        artistId: artistId
                    )
                )
            },
            searchCatalog: {
                try await handle.searchCatalogArtists(
                    catalog: $0,
                    name: $1
                )
            }
        )
    }
}

#if DEBUG
    extension PersonSources {
        /// Sources over fixed values, for shots and tests: the person's
        /// sources are `sources` and a catalog search finds `matches`.
        public static func fixed(
            sources: BridgePersonSources,
            matches: [BridgeCatalogArtistMatch] = []
        ) -> PersonSources {
            PersonSources(
                sources: { _ in .fixed(sources) },
                searchCatalog: { _, _ in matches }
            )
        }
    }
#endif
