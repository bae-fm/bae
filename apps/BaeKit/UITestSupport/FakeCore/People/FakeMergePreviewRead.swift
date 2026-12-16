#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    /// What merging two people shows, owed once.
    final class FakeMergePreviewRead: MergePreviewSubscription,
        @unchecked Sendable
    {
        private let values: PullQueue<BridgeMergePreview?>

        init(line: OwedAnswers, value: BridgeMergePreview?) {
            values = PullQueue(line: line, name: "MergePreviewSubscription")
            values.owe(value)
            super.init(noHandle: MergePreviewSubscription.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake read is made by init(line:value:)")
        }

        override func next() async throws -> BridgeMergePreview? {
            try await values.next()
        }

        override func cancel() async throws { values.cancel() }
    }
#endif
