import BaeKit

#if DEBUG
    /// A new device's request to be added, made from a fixture for shots and
    /// tests: it answers `info()` itself instead of asking core. It has no
    /// core object behind it, so passing it to a bridge call crashes.
    public final class PreviewAddDeviceRequest: BridgeAddDeviceRequest,
        @unchecked Sendable
    {
        private let fixture: BridgeAddDeviceRequestInfo

        public init(_ fixture: BridgeAddDeviceRequestInfo) {
            self.fixture = fixture
            super.init(noHandle: NoHandle())
        }

        public required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure(
                "a preview add-device request is made from a fixture"
            )
        }

        public override func info() -> BridgeAddDeviceRequestInfo {
            fixture
        }
    }
#endif
