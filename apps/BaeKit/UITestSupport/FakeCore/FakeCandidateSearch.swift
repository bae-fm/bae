#if DEBUG && os(macOS)
    import BaeKit
    import BaeKitStore
    import Foundation

    /// The catalog search of each candidate key, as the five reads a pane
    /// follows answer it: a key starts idle with no typed search, and a typed
    /// search settles in the answer the test gives (`answer`), which its
    /// head, sources and cards reads deliver. A test changes a key's run state
    /// and fails its reads.
    public final class FakeCandidateSearch: Sendable {
        /// What a typed search finds.
        public struct Answer: Sendable {
            public let head: BridgeTypedSearchHead
            public let sources: [BridgeSourceSearchEntry]
            public let groups: [BridgeReleaseGroup]

            public init(
                head: BridgeTypedSearchHead,
                sources: [BridgeSourceSearchEntry],
                groups: [BridgeReleaseGroup]
            ) {
                self.head = head
                self.sources = sources
                self.groups = groups
            }
        }

        /// What a search for a query finds; nil fails each search.
        public let answer = Recorded<
            (@Sendable (BridgeSearchQuery) -> Answer)?
        >(nil)

        /// What an earlier search found, which each read of a search owes as
        /// it opens, as core keeps a release's search.
        public let earlier = Recorded<Answer?>(nil)

        private let line: OwedAnswers
        private let runtimes = CallLog<(Data, FakeCandidateRuntimeRead)>()
        private let matches = CallLog<(Data, FakeCandidateCardsRead)>()
        private let heads = CallLog<(Data, FakeCandidateSearchHeadRead)>()
        private let sources = CallLog<
            (Data, FakeCandidateSearchSourcesRead)
        >()
        private let cards = CallLog<(Data, FakeCandidateSearchCardsRead)>()

        init(line: OwedAnswers) {
            self.line = line
        }

        func runtime(_ key: Data) -> CandidateRuntimeSubscription {
            line.record("import.subscribeCandidateRuntime")
            let read = FakeCandidateRuntimeRead(line: line, key: key)
            runtimes.record((key, read))
            read.values.owe(
                BridgeCandidateRuntimeSnapshot(
                    identifyState: .state(state: .idle),
                    hasGroups: false,
                    musicbrainzBusy: false
                )
            )
            return read
        }

        func identifyCards(_ key: Data) -> CandidateCardsSubscription {
            line.record("import.subscribeCandidateCards")
            let read = FakeCandidateCardsRead(line: line, key: key)
            matches.record((key, read))
            read.values.owe(BridgeCandidateCards(groups: []))
            return read
        }

        func head(_ key: Data) -> CandidateSearchHeadSubscription {
            line.record("import.subscribeCandidateSearchHead")
            let read = FakeCandidateSearchHeadRead(line: line, key: key)
            heads.record((key, read))
            read.values.owe(
                BridgeSearchHead(
                    typed: earlier.value?.head,
                    signals: nil,
                    artworkImage: nil
                )
            )
            return read
        }

        func searchSources(_ key: Data) -> CandidateSearchSourcesSubscription {
            line.record("import.subscribeCandidateSearchSources")
            let read = FakeCandidateSearchSourcesRead(line: line, key: key)
            sources.record((key, read))
            read.values.owe(
                BridgeSearchSources(sources: earlier.value?.sources ?? [])
            )
            return read
        }

        func searchCards(_ key: Data) -> CandidateSearchCardsSubscription {
            line.record("import.subscribeCandidateSearchCards")
            let read = FakeCandidateSearchCardsRead(line: line, key: key)
            cards.record((key, read))
            read.values.owe(
                BridgeSearchCards(groups: earlier.value?.groups ?? [])
            )
            return read
        }

        /// The run state reads of `key` owe `snapshot`.
        public func owe(
            runtime snapshot: BridgeCandidateRuntimeSnapshot,
            of key: Data
        ) {
            for (readKey, read) in runtimes.all where readKey == key {
                read.values.owe(snapshot)
            }
        }

        /// The match cards reads of `key` owe `cards`.
        public func owe(matches cards: BridgeCandidateCards, of key: Data) {
            for (readKey, read) in matches.all where readKey == key {
                read.values.owe(cards)
            }
        }

        /// The typed search's source reads of `key` owe `sources`.
        public func owe(sources entries: BridgeSearchSources, of key: Data) {
            for (readKey, read) in sources.all where readKey == key {
                read.values.owe(entries)
            }
        }

        /// The run state reads of `key` owe `error`.
        public func failRuntime(of key: Data, _ error: any Error) {
            for (readKey, read) in runtimes.all where readKey == key {
                read.values.owe(failure: error)
            }
        }

        /// The match cards reads of `key` owe `error`.
        public func failMatches(of key: Data, _ error: any Error) {
            for (readKey, read) in matches.all where readKey == key {
                read.values.owe(failure: error)
            }
        }

        /// The typed search's head reads of `key` owe `error`.
        public func failSearch(of key: Data, _ error: any Error) {
            for (readKey, read) in heads.all where readKey == key {
                read.values.owe(failure: error)
            }
        }

        /// Starts a typed search of `key`: its head, sources and cards reads
        /// owe the search's `answer`.
        func start(_ key: Data, _ query: BridgeSearchQuery) async throws {
            try await line.cancellableWrite(
                "import.startCandidateSearch",
                "\(key.base64EncodedString()), \(query)"
            ) {
                guard let answer = answer.value?(query) else {
                    throw BridgeError.Diagnostic(
                        category: .internal,
                        detail: "The fake has no answer for a catalog search."
                    )
                }
                for (readKey, read) in heads.all where readKey == key {
                    read.values.owe(
                        BridgeSearchHead(
                            typed: answer.head,
                            signals: nil,
                            artworkImage: nil
                        )
                    )
                }
                for (readKey, read) in sources.all where readKey == key {
                    read.values.owe(
                        BridgeSearchSources(sources: answer.sources)
                    )
                }
                for (readKey, read) in cards.all where readKey == key {
                    read.values.owe(BridgeSearchCards(groups: answer.groups))
                }
            }
        }
    }
#endif
