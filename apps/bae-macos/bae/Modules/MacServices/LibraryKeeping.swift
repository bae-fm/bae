import BaeKit
import BaeKitServices
import Foundation

/// The calls for a library that this Mac keeps for the person's other devices.
/// The iPhone's core has none of them.
public final class LibraryKeeping: Sendable, Observable {
    /// Make this Mac the computer that keeps the library, each step written
    /// into the setup's stream, and answer where the library then is.
    public let keepLibraryHere:
        @Sendable (BridgeStorageSetupRun) async throws -> BridgeStorageLocation
    /// Have devices connect on this network.
    public let setNetwork: @Sendable (BridgeServedNetwork) async throws -> Void
    /// Listen on this port, which is not 0.
    public let setPort: @Sendable (UInt16) async throws -> Void
    /// Tell devices that they reach this Mac at this address from away, as the
    /// person typed it; an empty one takes the address back.
    public let setExternalAddress:
        @Sendable (String) async throws -> BridgeExternalAddressOutcome
    /// Try again what failed, listening or announcing this Mac.
    public let retryServing: @Sendable () async throws -> Void

    public init(
        keepLibraryHere:
            @escaping @Sendable (BridgeStorageSetupRun) async throws ->
            BridgeStorageLocation = { _ in throw StubError.notImplemented },
        setNetwork:
            @escaping @Sendable (BridgeServedNetwork) async throws -> Void = {
                _ in throw StubError.notImplemented
            },
        setPort: @escaping @Sendable (UInt16) async throws -> Void = { _ in
            throw StubError.notImplemented
        },
        setExternalAddress:
            @escaping @Sendable (String) async throws ->
            BridgeExternalAddressOutcome = { _ in
                throw StubError.notImplemented
            },
        retryServing: @escaping @Sendable () async throws -> Void = {
            throw StubError.notImplemented
        }
    ) {
        self.keepLibraryHere = keepLibraryHere
        self.setNetwork = setNetwork
        self.setPort = setPort
        self.setExternalAddress = setExternalAddress
        self.retryServing = retryServing
    }

    public convenience init(handle: any AppHandleProtocol) {
        let sync = handle.sync()
        self.init(
            keepLibraryHere: { try await sync.keepLibraryHere(setup: $0) },
            setNetwork: { try await sync.setServedNetwork(network: $0) },
            setPort: { try await sync.setServingPort(port: $0) },
            setExternalAddress: {
                try await sync.setExternalAddress(address: $0)
            },
            retryServing: { try await sync.retryServing() }
        )
    }
}
