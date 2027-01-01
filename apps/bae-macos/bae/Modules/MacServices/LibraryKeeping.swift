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

    public init(
        keepLibraryHere:
            @escaping @Sendable (BridgeStorageSetupRun) async throws ->
            BridgeStorageLocation = { _ in throw StubError.notImplemented }
    ) {
        self.keepLibraryHere = keepLibraryHere
    }

    public convenience init(handle: any AppHandleProtocol) {
        let sync = handle.sync()
        self.init(
            keepLibraryHere: { try await sync.keepLibraryHere(setup: $0) }
        )
    }
}
