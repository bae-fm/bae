#if DEBUG
    import BaeKit

    /// The reset of one library, whose confirmations answer as the test says.
    final class FakeDeviceReset: BridgeDeviceReset, @unchecked Sendable {
        /// Records the confirmation named `call` and waits for its answer.
        private let answer:
            @Sendable (_ call: String) async throws -> BridgeBootstrapResult

        init(
            answer:
                @escaping @Sendable (String) async throws ->
                BridgeBootstrapResult
        ) {
            self.answer = answer
            super.init(noHandle: BridgeDeviceReset.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake reset is made by init(answer:)")
        }

        override func confirm(setup: BridgeLibrarySetup) async throws
            -> BridgeBootstrapResult
        {
            try await answer("confirmDeviceReset")
        }

        override func confirmSignedIn(setup: BridgeLibrarySetup) async throws
            -> BridgeBootstrapResult
        {
            try await answer("confirmDeviceResetSignedIn")
        }
    }
#endif
