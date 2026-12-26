#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    /// What merging two people shows, owed once and then again each time a
    /// test changes it.
    final class FakeMergePreviewRead: MergePreviewSubscription,
        @unchecked Sendable
    {
        /// The ids of the two people whose merge the read answers.
        let pair: [String]
        private let values: PullQueue<BridgeMergePreview?>

        init(
            line: OwedAnswers,
            pair: [String],
            result: Result<BridgeMergePreview?, any Error>
        ) {
            self.pair = pair
            values = PullQueue(
                line: line,
                name: "MergePreviewSubscription",
                arguments: .of(pair.joined(separator: ", ")),
                owesFirstAnswer: true
            )
            values.owe(result)
            super.init(noHandle: MergePreviewSubscription.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure(
                "a fake read is made by init(line:pair:result:)"
            )
        }

        /// The next pull answers `preview`, once the test hands it on.
        func owe(_ preview: BridgeMergePreview?) { values.owe(preview) }

        override func next() async throws -> BridgeMergePreview? {
            try await values.next()
        }

        override func cancel() async throws { values.cancel() }
    }
#endif
