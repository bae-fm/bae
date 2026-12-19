#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    /// One person of the library, none once they have left, as a test hands it
    /// to the app.
    public final class FakeMember: MemberSubscription, @unchecked Sendable {
        public let values: PullQueue<BridgeLibraryMember?>

        public init(line: OwedAnswers, member: BridgeLibraryMember?, id: String)
        {
            values = PullQueue(
                line: line,
                name: "MemberSubscription",
                arguments: .of("\(id)"),
                owesFirstAnswer: true
            )
            values.owe(member)
            super.init(noHandle: MemberSubscription.NoHandle())
        }

        public required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake core read is made by init(line:)")
        }

        public override func next() async throws -> BridgeLibraryMember? {
            try await values.next()
        }

        public override func cancel() async throws { values.cancel() }
    }
#endif
