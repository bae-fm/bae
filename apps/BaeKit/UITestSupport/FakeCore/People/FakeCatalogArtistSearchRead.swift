#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    /// The artists a catalog lists under a name, owed once.
    final class FakeCatalogArtistSearchRead: CatalogArtistSearchSubscription,
        @unchecked Sendable
    {
        private let values: PullQueue<BridgeCatalogSearchState>

        init(
            line: OwedAnswers,
            arguments: ReadArguments,
            value: BridgeCatalogSearchState
        ) {
            values = PullQueue(
                line: line,
                name: "CatalogArtistSearchSubscription",
                arguments: arguments,
                owesFirstAnswer: true
            )
            values.owe(value)
            super.init(noHandle: CatalogArtistSearchSubscription.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake read is made by init(line:value:)")
        }

        override func next() async throws -> BridgeCatalogSearchState {
            try await values.next()
        }

        override func cancel() async throws { values.cancel() }
    }
#endif
