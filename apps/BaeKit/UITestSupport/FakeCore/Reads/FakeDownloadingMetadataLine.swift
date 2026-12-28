#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    /// The Downloading metadata line, a value a test hands the app at a time.
    public final class FakeDownloadingMetadataLine:
        DownloadingMetadataLineSubscription, @unchecked Sendable
    {
        public let values: PullQueue<BridgeMetadataActivity?>

        public init(line: OwedAnswers) {
            values = PullQueue(
                line: line,
                name: "DownloadingMetadataLineSubscription",
                arguments: .nothing,
                registered: false,
                owesFirstAnswer: true
            )
            super
                .init(
                    noHandle: DownloadingMetadataLineSubscription.NoHandle()
                )
        }

        /// The app made this read: the line numbers it.
        public func subscriptionMade() { values.made() }

        public required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake core read is made by init(line:)")
        }

        public override func next() async throws -> BridgeMetadataActivity? {
            try await values.next()
        }

        public override func cancel() async throws { values.cancel() }
    }
#endif
