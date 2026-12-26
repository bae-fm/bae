#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    /// A storage setup whose steps stream carries the one step it reports,
    /// if any, and which never reports passing its point of no return: the
    /// later pulls wait until the app cancels them.
    final class FakeStorageSetupRun: BridgeStorageSetupRun, @unchecked Sendable
    {
        private let line: OwedAnswers
        private let step: BridgeStorageSetupProgress?

        init(line: OwedAnswers, reporting step: BridgeStorageSetupProgress?) {
            self.line = line
            self.step = step
            super.init(noHandle: BridgeStorageSetupRun.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake setup is made by init(line:)")
        }

        override func feedSetupSteps() -> BridgeStorageSetupStream {
            FakeStorageSetupStream(line: line, reporting: step)
        }

        override func subscribeStorageFinishing()
            -> StorageSetupFinishingSubscription
        {
            FakeStorageSetupFinishing(line: line)
        }
    }

    /// A setup's steps stream that answers the step it was given, if any: a
    /// later pull waits until the stream is cancelled, then answers that it
    /// was.
    final class FakeStorageSetupStream: BridgeStorageSetupStream,
        @unchecked Sendable
    {
        private let changes: PullQueue<[BridgeStorageSetupChange]>

        init(line: OwedAnswers, reporting step: BridgeStorageSetupProgress?) {
            let changes = PullQueue<[BridgeStorageSetupChange]>(
                line: line,
                name: "BridgeStorageSetupStream",
                arguments: .nothing,
                owesFirstAnswer: false
            )
            if let step {
                changes.owe([
                    BridgeStorageSetupChange(key: Data(), value: step)
                ])
            }
            self.changes = changes
            super.init(noHandle: BridgeStorageSetupStream.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake read is made by init(line:)")
        }

        override func next() async throws -> [BridgeStorageSetupChange] {
            try await changes.next()
        }

        override func cancel() { changes.cancel() }
    }

    /// Whether a setup is past its point of no return, which the fake never
    /// reports: a pull waits until the app cancels it.
    final class FakeStorageSetupFinishing: StorageSetupFinishingSubscription,
        @unchecked Sendable
    {
        private let values: PullQueue<Bool>

        init(line: OwedAnswers) {
            values = PullQueue(
                line: line,
                name: "StorageSetupFinishingSubscription",
                arguments: .nothing,
                owesFirstAnswer: false
            )
            super.init(noHandle: StorageSetupFinishingSubscription.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake read is made by init(line:)")
        }

        override func next() async throws -> Bool {
            try await values.next()
        }

        override func cancel() async throws { values.cancel() }
    }
#endif
