#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    /// One of the album page's reads, `releaseDetails`: it shows no details
    /// until `setId`, which owes none for that release.
    final class FakeReleaseDetailsRead: ReleaseDetailsSubscription,
        @unchecked Sendable
    {
        private let line: OwedAnswers
        private let values: PullQueue<BridgeReleaseDetailsSnapshot>

        init(line: OwedAnswers) {
            self.line = line
            values = PullQueue(line: line, name: "ReleaseDetailsSubscription")
            super.init(noHandle: ReleaseDetailsSubscription.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake read is made by init(line:)")
        }

        override func setId(id: String) throws {
            line.record("releaseDetails.setId", id)
            values.owe(BridgeReleaseDetailsSnapshot(id: id, value: nil))
        }

        override func next() async throws -> BridgeReleaseDetailsSnapshot {
            try await values.next()
        }

        override func cancel() async throws { values.cancel() }
    }
#endif
