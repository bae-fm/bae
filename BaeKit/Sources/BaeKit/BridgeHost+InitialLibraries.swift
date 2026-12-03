import os.log

private let logger = Logger.bae("InitialLibraries")

extension BridgeHost {
    /// The libraries on this device. A UI test's launch on a device with
    /// none names the device it stands for (`uiTestDevice`), and the listing
    /// then holds a library created first, so the launch can write the test's
    /// fixture into it when it opens the library by id. The created library
    /// is released at once, never opened: the open by id waits for its store
    /// to close, as for any released library.
    public func initialLibraries(
        uiTestDevice: String?
    ) async throws -> BridgeLibraryListing {
        let listing = try await listLibraries()
        logger.info("startup: the first listing is done")
        #if DEBUG
            if listing.libraries.isEmpty, let uiTestDevice {
                _ = try await createLibrary(
                    name: nil,
                    creatorName: "UI Test",
                    deviceName: uiTestDevice,
                    setup: BridgeLibrarySetup(host: self)
                )
                logger.info("startup: the test's library is created")
                return try await listLibraries()
            }
        #endif
        return listing
    }
}
