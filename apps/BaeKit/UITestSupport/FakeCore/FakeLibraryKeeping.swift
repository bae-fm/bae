#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    /// The calls of a `FakeSync` for a library that this Mac keeps, which the
    /// iPhone's core has none of.
    public class FakeLibraryKeeping: FakeSyncStorageSetup, @unchecked Sendable {
        #if os(macOS)
            private let read = Recorded<SilentKeptLibrary?>(nil)
            /// Whether this Mac keeps the library.
            private let keptLibrary = Recorded<BridgeKeptLibrary>(.elsewhere)
            /// What an external address answers, when a test sets it.
            public let externalAddressOutcome =
                Recorded<BridgeExternalAddressOutcome>(.saved)
            /// What a change of how this Mac serves the library fails with, when
            /// a test sets it.
            public let keepingError = Recorded<BridgeError?>(nil)

            /// The answer the test gives the app's read of it, now or when
            /// the app opens it.
            public func oweKeptLibrary(_ kept: BridgeKeptLibrary) {
                keptLibrary.change { $0 = kept }
                read.value?.values.owe(kept)
            }

            public override func subscribeKeptLibrary()
                -> KeptLibrarySubscription
            {
                let opened = SilentKeptLibrary(line: line)
                read.change { $0 = opened }
                opened.values.owe(keptLibrary.value)
                return opened
            }

            public override func setServedNetwork(network: BridgeServedNetwork)
                async throws
            {
                try await line.cancellableWrite(
                    "setServedNetwork",
                    String(describing: network)
                ) {
                    if let error = keepingError.value { throw error }
                    changeKept { $0.network = network }
                }
            }

            public override func setServingPort(port: UInt16) async throws {
                try await line.cancellableWrite("setServingPort", "\(port)") {
                    if let error = keepingError.value { throw error }
                    changeKept { $0.port = port }
                }
            }

            public override func setExternalAddress(address: String)
                async throws -> BridgeExternalAddressOutcome
            {
                try await line.cancellableWrite("setExternalAddress", address) {
                    if let error = keepingError.value { throw error }
                    let outcome = externalAddressOutcome.value
                    if outcome == .saved {
                        changeKept {
                            $0.external = address.isEmpty ? nil : address
                        }
                    }
                    return outcome
                }
            }

            public override func retryServing() async throws {
                try await line.cancellableWrite("retryServing") {}
            }

            /// Changes what this Mac's serving of the library shows.
            private func changeKept(
                _ change: (inout BridgeKeptHere) -> Void
            ) {
                guard case .here(var kept) = keptLibrary.value else { return }
                change(&kept)
                oweKeptLibrary(.here(kept: kept))
            }
        #endif
    }
#endif
