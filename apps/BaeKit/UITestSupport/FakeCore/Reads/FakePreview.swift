#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    /// Preview states a test hands the app one at a time.
    public final class FakePreview: PreviewSubscription, @unchecked Sendable {
        private let values: PullQueue<BridgePreviewState>

        public init(line: OwedAnswers) {
            values = PullQueue(
                line: line,
                name: "PreviewSubscription",
                arguments: .nothing,
                registered: false,
                owesFirstAnswer: true
            )
            super.init(noHandle: PreviewSubscription.NoHandle())
        }

        /// The app made this read: the line numbers it.
        public func subscriptionMade() { values.made() }

        public required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake core read is made by init(line:)")
        }

        public func deliver(_ value: BridgePreviewState) {
            values.deliver(value)
        }

        public override func next() async throws -> BridgePreviewState {
            try await values.next()
        }

        public override func cancel() async throws { values.cancel() }
    }
#endif
