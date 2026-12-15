#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    /// Saving settings that never change after the ones the service was built
    /// with: a pull waits until the caller cancels it.
    public final class SilentSaving: SavingSubscription, @unchecked Sendable {
        private let values: PullQueue<BridgeSaving>

        public init(line: OwedAnswers) {
            values = PullQueue(line: line, name: "SavingSubscription")
            super.init(noHandle: SavingSubscription.NoHandle())
        }

        public required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake core read is made by init(line:)")
        }

        public override func next() async throws -> BridgeSaving {
            try await values.next()
        }

        public override func cancel() async throws { values.cancel() }
    }
#endif
