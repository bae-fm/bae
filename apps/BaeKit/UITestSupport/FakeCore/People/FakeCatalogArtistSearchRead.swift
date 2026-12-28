#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    /// The artists a catalog lists under a name, and the answers that a test
    /// changes them to.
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

        /// The next pull answers `value`, once the test hands it on.
        func owe(_ value: BridgeCatalogSearchState) {
            values.owe(value)
        }

        /// The next pull answers that the read failed with `error`, once the
        /// test hands it on.
        func owe(failure error: any Error) {
            values.owe(failure: error)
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
