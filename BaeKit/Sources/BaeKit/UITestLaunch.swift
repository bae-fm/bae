import Synchronization

/// The libraries on this device. A UI test's launch on a device with none
/// names the device it stands for (`uiTestDevice`), and the listing then
/// holds a library created first: opened and closed, so the launch can
/// write the test's fixture into it when it opens the library by id.
public func discoverInitialLibraries(
    host: BridgeHost,
    uiTestDevice: String?
) async throws -> BridgeLibraryListing {
    let listing = try await host.listLibraries()
    #if DEBUG
        if listing.libraries.isEmpty, let uiTestDevice {
            let created = try await host.createLibrary(
                name: nil,
                creatorName: "UI Test",
                deviceName: uiTestDevice,
                setup: BridgeLibrarySetup(host: host)
            )
            let app = try created.open(restorePlayback: false)
            try app.closeLibrary(closing: nil)
            return try await host.listLibraries()
        }
    #endif
    return listing
}

#if DEBUG
    /// The fixture a UI test names, which the first library this process
    /// opens is written from: a later open finds the library already holding
    /// it.
    public final class UITestFixture: Sendable {
        private let path: Mutex<String?>

        public init(path: String?) {
            self.path = Mutex(path)
        }

        /// The fixture's path the first time it is asked for, then `nil`.
        public func take() -> String? {
            path.withLock { path in
                defer { path = nil }
                return path
            }
        }
    }
#endif
