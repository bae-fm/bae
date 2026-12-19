#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    #if os(macOS)
        /// Where the watched folders' scans stand, which the test hands on once the app reads it.
        public final class FakeFolderScans: FolderScansSubscription,
            @unchecked Sendable
        {
            let values: PullQueue<BridgeFolderScans>

            public init(line: OwedAnswers) {
                values = PullQueue(
                    line: line,
                    name: "FolderScansSubscription",
                    arguments: .nothing,
                    owesFirstAnswer: true
                )
                super.init(noHandle: FolderScansSubscription.NoHandle())
            }

            public required init(unsafeFromHandle handle: UInt64) {
                preconditionFailure("a fake core read is made by init(line:)")
            }

            public override func next() async throws -> BridgeFolderScans {
                try await values.next()
            }

            public override func cancel() async throws { values.cancel() }

            /// The app names the alerts it raised: the fake's answer stays as it is.
            public override func setRaised(raised: [BridgeFolderScanAlert])
                throws
            {}
        }
    #endif
#endif
