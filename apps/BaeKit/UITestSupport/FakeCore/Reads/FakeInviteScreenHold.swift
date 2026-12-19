#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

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
