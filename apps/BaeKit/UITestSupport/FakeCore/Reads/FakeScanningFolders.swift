#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    #if os(macOS)
        /// The folders being scanned, which the test hands on once the app reads them.
        public final class FakeScanningFolders: ScanningFoldersSubscription,
            @unchecked Sendable
        {
            let values: PullQueue<[BridgeScanningFolder]>

            public init(line: OwedAnswers) {
                values = PullQueue(
                    line: line,
                    name: "ScanningFoldersSubscription",
                    arguments: .nothing,
                    owesFirstAnswer: true
                )
                super.init(noHandle: ScanningFoldersSubscription.NoHandle())
            }

            public required init(unsafeFromHandle handle: UInt64) {
                preconditionFailure("a fake core read is made by init(line:)")
            }

            public override func next() async throws -> [BridgeScanningFolder] {
                try await values.next()
            }

            public override func cancel() async throws { values.cancel() }
        }
    #endif
#endif
