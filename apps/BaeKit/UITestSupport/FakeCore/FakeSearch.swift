#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    extension BridgeSearchResults {
        public static func fake(
            albums: [BridgeAlbumSearchResult] = [],
            artists: [BridgeArtistSummary] = [],
            tracks: [BridgeListedTrack] = [],
            composers: [BridgeComposerSummary] = [],
            works: [BridgeWorkSummary] = []
        ) -> Self {
            Self(
                albums: albums,
                artists: artists,
                tracks: tracks.map { BridgeTrackRow(track: $0, current: nil) },
                composers: composers,
                works: works,
                found: !albums.isEmpty || !artists.isEmpty || !tracks.isEmpty
                    || !composers.isEmpty || !works.isEmpty,
                sectionCounts: .init(
                    albums: UInt64(albums.count),
                    artists: UInt64(artists.count),
                    tracks: UInt64(tracks.count),
                    composers: UInt64(composers.count),
                    works: UInt64(works.count)
                )
            )
        }
    }

    final class FakeSearch: BridgeSearch, @unchecked Sendable {
        private let line: OwedAnswers
        private let results: [String: BridgeSearchResults]
        private let failure: Recorded<BridgeError?>

        init(
            line: OwedAnswers,
            results: [String: BridgeSearchResults],
            failure: Recorded<BridgeError?>
        ) {
            self.line = line
            self.results = results
            self.failure = failure
            super.init(noHandle: BridgeSearch.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure(
                "a fake search is made by init(line:results:failure:)"
            )
        }

        override func subscribeLibrarySearch() -> LibrarySearchSubscription {
            line.record("subscribeLibrarySearch")
            return FakeLibrarySearchRead(
                line: line,
                results: results,
                failure: failure
            )
        }
    }

    private final class FakeLibrarySearchRead: LibrarySearchSubscription,
        @unchecked Sendable
    {
        private let line: OwedAnswers
        private let results: [String: BridgeSearchResults]
        private let failure: Recorded<BridgeError?>
        private let values: PullQueue<BridgeLibrarySearchSnapshot>
        private let lock = NSLock()
        private var revision: UInt64?
        private var standingQuery: String?

        init(
            line: OwedAnswers,
            results: [String: BridgeSearchResults],
            failure: Recorded<BridgeError?>
        ) {
            self.line = line
            self.results = results
            self.failure = failure
            values = PullQueue(
                line: line,
                name: "LibrarySearchSubscription",
                arguments: .nothing,
                owesFirstAnswer: true
            )
            super.init(noHandle: LibrarySearchSubscription.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure(
                "a fake search read is made by init(line:results:failure:)"
            )
        }

        override func setQuery(query: String?) throws -> UInt64 {
            lock.withLock {
                line.record("librarySearch.setQuery", query ?? "")
                // As in core, repeating the standing query keeps its revision
                // and owes no answer.
                guard query != standingQuery else { return revision ?? 0 }
                standingQuery = query
                values.reads(query ?? "", awaitsFirstAnswer: false)
                let nextRevision = (revision ?? 0) + 1
                revision = nextRevision
                if query != nil, let error = failure.value {
                    values.owe(failure: error)
                    return nextRevision
                }
                let result =
                    query.map { query in
                        guard let result = results[query] else {
                            preconditionFailure(
                                "The test supplied no library search results for \(query)."
                            )
                        }
                        return result
                    } ?? .fake()
                values.owe(
                    .init(
                        query: query,
                        results: result,
                        requestRevision: nextRevision
                    )
                )
                return nextRevision
            }
        }

        override func next() async throws -> BridgeLibrarySearchSnapshot {
            // A query set before the first pull replaces the empty request.
            lock.withLock {
                guard revision == nil else { return }
                revision = 0
                values.owe(
                    .init(query: nil, results: .fake(), requestRevision: 0)
                )
            }
            return try await values.next()
        }

        override func cancel() async throws {
            try await values.cancelWhenHandedOn()
        }
    }
#endif
