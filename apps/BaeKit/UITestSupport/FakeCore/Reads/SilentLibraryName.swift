#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    /// The library's name, which never changes: a pull waits until it is
    /// cancelled.
    public final class SilentLibraryName: LibraryNameSubscription,
        @unchecked Sendable
    {
        public let values: PullQueue<String>

        public init(line: OwedAnswers) {
            values = PullQueue(
                line: line,
                name: "LibraryNameSubscription",
                arguments: .nothing,
                owesFirstAnswer: true
            )
            super.init(noHandle: LibraryNameSubscription.NoHandle())
        }

        public required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake core read is made by init(line:)")
        }

        public override func next() async throws -> String {
            try await values.next()
        }

        public override func cancel() async throws { values.cancel() }
    }
#endif
