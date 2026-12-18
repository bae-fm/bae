#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    /// The saving settings a fake library owes to an open read.
    public final class SilentSaving: SavingSubscription, @unchecked Sendable {
        let values: PullQueue<BridgeSaving>

        public init(line: OwedAnswers) {
            values = PullQueue(
                line: line,
                name: "SavingSubscription",
                arguments: .nothing
            )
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
    final class FakeSavePreset: SavePresetSubscription, @unchecked Sendable {
        let values: PullQueue<BridgeSavePreset?>

        init(line: OwedAnswers, arguments: ReadArguments) {
            values = PullQueue(
                line: line,
                name: "SavePresetSubscription",
                arguments: arguments
            )
            super.init(noHandle: SavePresetSubscription.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake core read is made by init(line:)")
        }

        override func next() async throws -> BridgeSavePreset? {
            try await values.next()
        }

        override func cancel() async throws { values.cancel() }
    }
#endif
