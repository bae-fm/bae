#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    #if os(macOS)
        /// An import stream nothing feeds, which holds nothing: a pull waits
        /// until the stream is cancelled, then answers that it was.
        public final class NoopImportFastValueStream: ImportFastValueStream,
            @unchecked Sendable
        {
            private let keys: PullQueue<[BridgeImportFastValueChange]>

            public init(line: OwedAnswers, registered: Bool = true) {
                keys = PullQueue(
                    line: line,
                    name: "ImportFastValueStream",
                    arguments: .nothing,
                    registered: registered,
                    owesFirstAnswer: false
                )
                super.init(noHandle: ImportFastValueStream.NoHandle())
            }

            public required init(unsafeFromHandle handle: UInt64) {
                preconditionFailure("a fake core read is made by init(line:)")
            }

            public override func next() async throws
                -> [BridgeImportFastValueChange]
            {
                try await keys.next()
            }

            public override func cancel() {
                keys.cancel()
            }
        }
    #endif
#endif
