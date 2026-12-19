#if DEBUG && os(macOS)
    import BaeKit
    import BaeKitStore

    /// The object core hands for one apply of a catalog release.
    final class FakeCatalogApply: BridgeCatalogApply, @unchecked Sendable {
        init() {
            super.init(noHandle: BridgeCatalogApply.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake core apply is made by init()")
        }
    }

    /// The network read an apply waits on: none, since the fake's applies
    /// read nothing from a network.
    final class FakeCatalogApplyStepRead: CatalogApplyStepSubscription,
        @unchecked Sendable
    {
        private let values: PullQueue<BridgeCatalogApplyStep?>

        init(line: OwedAnswers) {
            values = PullQueue(
                line: line,
                name: "CatalogApplyStepSubscription",
                arguments: .nothing,
                owesFirstAnswer: true
            )
            super.init(noHandle: CatalogApplyStepSubscription.NoHandle())
            values.owe(nil)
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake core read is made by init(line:)")
        }

        override func next() async throws -> BridgeCatalogApplyStep? {
            try await values.next()
        }

        override func cancel() async throws { values.cancel() }
    }
#endif
