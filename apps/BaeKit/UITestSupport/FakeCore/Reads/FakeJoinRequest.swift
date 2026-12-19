#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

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
#endif
