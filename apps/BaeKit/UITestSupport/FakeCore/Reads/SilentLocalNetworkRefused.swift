#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    /// Whether the system refuses bae the local network, which stays as the
    /// host said when the app opened the read: a pull waits until it is
    /// cancelled.
    final class SilentLocalNetworkRefused: LocalNetworkRefusedSubscription,
        @unchecked Sendable
    {
        let values: PullQueue<Bool>

        init(line: OwedAnswers) {
            values = PullQueue(
                line: line,
                name: "LocalNetworkRefusedSubscription",
                arguments: .nothing,
                owesFirstAnswer: true
            )
            super.init(noHandle: LocalNetworkRefusedSubscription.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake core read is made by init(line:)")
        }

        override func next() async throws -> Bool { try await values.next() }

        override func cancel() async throws { values.cancel() }
    }
#endif
