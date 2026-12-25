#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    #if os(macOS)
        /// An import stream that carries the changes a test gives it: a pull
        /// waits until the test gives more or the stream is cancelled.
        public final class FakeImportFastValueStream: ImportFastValueStream,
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

            /// Gives the stream `changes`, which the next pull answers.
            public func owe(_ changes: [BridgeImportFastValueChange]) {
                keys.owe(changes)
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
