#if DEBUG
    import BaeKit

    /// A reset that a test shows the warning of and never confirms.
    final class FakeDeviceReset: BridgeDeviceReset, @unchecked Sendable {
        init() {
            super.init(noHandle: BridgeDeviceReset.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake reset is made by init()")
        }
    }
#endif
