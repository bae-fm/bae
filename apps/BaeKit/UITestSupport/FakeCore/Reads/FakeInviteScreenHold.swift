#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    /// The invite sheet's request to sync often, whose release the line
    /// records.
    final class FakeInviteScreenHold: BridgeInviteScreenHold,
        @unchecked Sendable
    {
        private let line: OwedAnswers

        init(line: OwedAnswers) {
            self.line = line
            super.init(noHandle: BridgeInviteScreenHold.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake hold is made by init(line:)")
        }

        override func release() {
            line.record("BridgeInviteScreenHold.release")
        }
    }
#endif
