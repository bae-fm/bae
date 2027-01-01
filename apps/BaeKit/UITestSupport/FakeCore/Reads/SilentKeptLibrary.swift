#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    #if os(macOS)
        /// Whether this Mac keeps the library, which changes when a test says
        /// so: a pull waits until then or until it is cancelled.
        final class SilentKeptLibrary: KeptLibrarySubscription,
            @unchecked Sendable
        {
            let values: PullQueue<BridgeKeptLibrary>

            init(line: OwedAnswers) {
                values = PullQueue(
                    line: line,
                    name: "KeptLibrarySubscription",
                    arguments: .nothing,
                    owesFirstAnswer: true
                )
                super.init(noHandle: KeptLibrarySubscription.NoHandle())
            }

            required init(unsafeFromHandle handle: UInt64) {
                preconditionFailure("a fake core read is made by init(line:)")
            }

            override func next() async throws -> BridgeKeptLibrary {
                try await values.next()
            }

            override func cancel() async throws { values.cancel() }
        }
    #endif
#endif
