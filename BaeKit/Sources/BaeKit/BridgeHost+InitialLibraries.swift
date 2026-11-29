extension BridgeHost {
    /// The libraries on this device. A UI test's launch on a device with
    /// none names the device it stands for (`uiTestDevice`), and the listing
    /// then holds a library created first: opened and closed, so the launch
    /// can write the test's fixture into it when it opens the library by id.
    public func initialLibraries(
        uiTestDevice: String?
    ) async throws -> BridgeLibraryListing {
        let listing = try await listLibraries()
        #if DEBUG
            if listing.libraries.isEmpty, let uiTestDevice {
                let created = try await createLibrary(
                    name: nil,
                    creatorName: "UI Test",
                    deviceName: uiTestDevice,
                    setup: BridgeLibrarySetup(host: self)
                )
                let app = try created.open(restorePlayback: false)
                try app.closeLibrary(closing: nil)
                return try await listLibraries()
            }
        #endif
        return listing
    }
}
