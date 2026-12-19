#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    /// The receivers the cast picker and the Playback settings list, which owe
    /// the list the test gave and then nothing.
    public final class FakeCastReceivers: CastReceiversSubscription,
        @unchecked Sendable
    {
        private let values: PullQueue<[BridgeListedCastReceiver]>

        public init(line: OwedAnswers, receivers: [BridgeListedCastReceiver]?) {
            values = PullQueue(
                line: line,
                name: "CastReceiversSubscription",
                arguments: .nothing,
                owesFirstAnswer: true
            )
            if let receivers { values.owe(receivers) }
            super.init(noHandle: CastReceiversSubscription.NoHandle())
        }

        public required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake read is made by init(line:receivers:)")
        }

        func owe(_ receivers: [BridgeListedCastReceiver]) {
            values.owe(receivers)
        }

        public override func next() async throws -> [BridgeListedCastReceiver] {
            try await values.next()
        }

        public override func cancel() async throws { values.cancel() }
    }

    /// Whether the cast picker lists nothing, which owes the answer the test
    /// gave and then nothing.
    public final class FakeCastListsNothing: CastPickerListsNothingSubscription,
        @unchecked Sendable
    {
        private let values: PullQueue<Bool>

        public init(line: OwedAnswers, listsNothing: Bool?) {
            values = PullQueue(
                line: line,
                name: "CastPickerListsNothingSubscription",
                arguments: .nothing,
                owesFirstAnswer: true
            )
            if let listsNothing { values.owe(listsNothing) }
            super.init(noHandle: CastPickerListsNothingSubscription.NoHandle())
        }

        func owe(_ listsNothing: Bool) {
            values.owe(listsNothing)
        }

        public required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure(
                "a fake read is made by init(line:listsNothing:)"
            )
        }

        public override func next() async throws -> Bool {
            try await values.next()
        }

        public override func cancel() async throws { values.cancel() }
    }
#endif
