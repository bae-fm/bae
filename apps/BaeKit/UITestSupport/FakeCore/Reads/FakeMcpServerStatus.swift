#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    #if os(macOS)
        /// What the MCP server is doing, which owes the status it has when the
        /// app reads it and each later one the fake hands on.
        public final class FakeMcpServerStatus: McpServerStatusSubscription,
            @unchecked Sendable
        {
            let values: PullQueue<BridgeServerStatus>

            public init(line: OwedAnswers) {
                values = PullQueue(
                    line: line,
                    name: "McpServerStatusSubscription",
                    arguments: .nothing,
                    owesFirstAnswer: true
                )
                super.init(noHandle: McpServerStatusSubscription.NoHandle())
            }

            public required init(unsafeFromHandle handle: UInt64) {
                preconditionFailure("a fake core read is made by init(line:)")
            }

            public override func next() async throws -> BridgeServerStatus {
                try await values.next()
            }

            public override func cancel() async throws { values.cancel() }
        }
    #endif
#endif
