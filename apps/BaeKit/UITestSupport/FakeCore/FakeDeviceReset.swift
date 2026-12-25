#if DEBUG
    import BaeKit

    /// The reset of one library, whose confirmations answer as the test says.
    final class FakeDeviceReset: BridgeDeviceReset, @unchecked Sendable {
        /// The confirmation that resets with the sign-in core kept.
        private let confirmation:
            @Sendable () async throws -> BridgeBootstrapResult
        /// The confirmation that signs in again first, which the app cancels
        /// through the cancellation it passes.
        private let signedIn:
            @Sendable (BridgeCancellation) async throws ->
                BridgeBootstrapResult

        init(
            confirm:
                @escaping @Sendable () async throws -> BridgeBootstrapResult,
            confirmSignedIn:
                @escaping @Sendable (BridgeCancellation) async throws ->
                BridgeBootstrapResult
        ) {
            confirmation = confirm
            signedIn = confirmSignedIn
            super.init(noHandle: BridgeDeviceReset.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure(
                "a fake reset is made by init(confirm:confirmSignedIn:)"
            )
        }

        override func confirm(setup: BridgeLibrarySetup) async throws
            -> BridgeBootstrapResult
        {
            try await confirmation()
        }

        override func confirmSignedIn(
            setup: BridgeLibrarySetup,
            cancellation: BridgeCancellation
        ) async throws -> BridgeBootstrapResult {
            try await signedIn(cancellation)
        }
    }
#endif
