#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    #if os(macOS)
        /// What the Subsonic server is doing, which never changes: a pull waits
        /// until it is cancelled.
        public final class SilentSubsonic: SubsonicSubscription,
            @unchecked Sendable
        {
            let values: PullQueue<BridgeSubsonicView>

            public init(line: OwedAnswers) {
                values = PullQueue(
                    line: line,
                    name: "SubsonicSubscription",
                    arguments: .nothing,
                    owesFirstAnswer: true
                )
                super.init(noHandle: SubsonicSubscription.NoHandle())
            }

            public required init(unsafeFromHandle handle: UInt64) {
                preconditionFailure("a fake core read is made by init(line:)")
            }

            public override func next() async throws -> BridgeSubsonicView {
                try await values.next()
            }

            public override func cancel() async throws { values.cancel() }
        }
    #endif
#endif
