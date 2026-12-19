#if DEBUG && os(macOS)
    import BaeKit
    import BaeKitStore
    import Foundation

    /// The catalog search of each candidate key, as the five reads a pane
    /// follows answer it: a key starts idle with no typed search, and a typed
    /// search moves through the states the test gives (`steps`), each of
    /// which its head, sources and cards reads deliver in turn.
    public final class FakeCandidateSearch: Sendable {
        /// One state of a typed search.
        public struct Step: Sendable {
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

        /// The states a search for a query moves through, first first; nil
        /// fails each search.
        public let steps = Recorded<
            (@Sendable (BridgeSearchQuery) -> [Step])?
        >(nil)

        private let line: OwedAnswers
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
            read.values.owe(
                BridgeCandidateRuntimeSnapshot(
                    identifyState: .state(state: .idle),
                    hasGroups: false
                )
            )
            return read
        }

        func identifyCards(_ key: Data) -> CandidateCardsSubscription {
            line.record("import.subscribeCandidateCards")
            let read = FakeCandidateCardsRead(line: line, key: key)
            read.values.owe(BridgeCandidateCards(groups: [], agreements: [:]))
            return read
        }

        func head(_ key: Data) -> CandidateSearchHeadSubscription {
            line.record("import.subscribeCandidateSearchHead")
            let read = FakeCandidateSearchHeadRead(line: line, key: key)
            heads.record((key, read))
            read.values.owe(BridgeSearchHead(typed: nil, signals: nil))
            return read
        }

        func searchSources(_ key: Data) -> CandidateSearchSourcesSubscription {
            line.record("import.subscribeCandidateSearchSources")
            let read = FakeCandidateSearchSourcesRead(line: line, key: key)
            sources.record((key, read))
            read.values.owe(BridgeSearchSources(sources: []))
            return read
        }

        func searchCards(_ key: Data) -> CandidateSearchCardsSubscription {
            line.record("import.subscribeCandidateSearchCards")
            let read = FakeCandidateSearchCardsRead(line: line, key: key)
            cards.record((key, read))
            read.values.owe(BridgeSearchCards(groups: []))
            return read
        }

        /// Starts a typed search of `key`: its head, sources and cards reads
        /// owe each state of `steps` in turn.
        func start(_ key: Data, _ query: BridgeSearchQuery) async throws {
            try await line.call(
                "import.startCandidateSearch",
                "\(key.base64EncodedString()), \(query)"
            ) {
                guard let steps = steps.value else {
                    throw BridgeError.Diagnostic(
                        category: .internal,
                        detail: "The fake has no answer for a catalog search."
                    )
                }
                for step in steps(query) {
                    for (readKey, read) in heads.all where readKey == key {
                        read.values.owe(
                            BridgeSearchHead(typed: step.head, signals: nil)
                        )
                    }
                    for (readKey, read) in sources.all where readKey == key {
                        read.values.owe(
                            BridgeSearchSources(sources: step.sources)
                        )
                    }
                    for (readKey, read) in cards.all where readKey == key {
                        read.values.owe(BridgeSearchCards(groups: step.groups))
                    }
                }
            }
        }
    }
#endif
