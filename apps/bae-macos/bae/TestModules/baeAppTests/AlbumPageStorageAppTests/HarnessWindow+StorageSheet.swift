import AppKit

@testable import baeAppHost

extension HarnessWindow {
    /// Opens the Storage sheet of the album's page from the album's menu, in
    /// the window's key focus, and waits until its reads have answered.
    func openStorageSheet() async throws -> NSWindow {
        let options = try enabledElement(named: "Album options")
        try click(centerOf: options)
        try await chooseInMenu("Manage storage…")
        let sheet = try await openSheet()
        try await settled()
        return sheet
    }
}
