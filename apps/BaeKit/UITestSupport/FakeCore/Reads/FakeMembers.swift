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

    /// Where Add a device's pairing is, a status a test hands the app at a
    /// time.
    public final class FakeAddDeviceStatus: AddDeviceStatusSubscription,
        @unchecked Sendable
    {
        public let values: PullQueue<BridgeAddDeviceStatus>

        public init(line: OwedAnswers, pairing: String) {
            values = PullQueue(
                line: line,
                name: "AddDeviceStatusSubscription",
                arguments: .of("\(pairing)"),
                owesFirstAnswer: true
            )
            // Core answers a new read at once: no device has asked yet.
            values.owe(.waiting(request: nil))
            super.init(noHandle: AddDeviceStatusSubscription.NoHandle())
        }

        public required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake core read is made by init(line:)")
        }

        public override func next() async throws -> BridgeAddDeviceStatus {
            try await values.next()
        }

        public override func cancel() async throws { values.cancel() }
    }

    /// A join request that says `answer`.
    public final class FakeJoinRequest: BridgeJoinRequest, @unchecked Sendable {
        private let answer: BridgeJoinRequestInfo

        public init(_ answer: BridgeJoinRequestInfo) {
            self.answer = answer
            super.init(noHandle: BridgeJoinRequest.NoHandle())
        }

        public required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake join request is made by init(_:)")
        }

        public override func info() -> BridgeJoinRequestInfo { answer }
    }

    /// A new device's request that says `answer`.
    public final class FakeAddDeviceRequest: BridgeAddDeviceRequest,
        @unchecked Sendable
    {
        private let answer: BridgeAddDeviceRequestInfo

        public init(_ answer: BridgeAddDeviceRequestInfo) {
            self.answer = answer
            super.init(noHandle: BridgeAddDeviceRequest.NoHandle())
        }

        public required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake device request is made by init(_:)")
        }

        public override func info() -> BridgeAddDeviceRequestInfo { answer }
    }

    /// The invite sheet's request to sync often, whose release does nothing.
    final class FakeInviteScreenHold: BridgeInviteScreenHold,
        @unchecked Sendable
    {
        init() {
            super.init(noHandle: BridgeInviteScreenHold.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake hold is made by init()")
        }

        override func release() {}
    }
#endif
