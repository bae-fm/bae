import AppKit
import BaeKit
import BaeKitServices
import FakeCore
import SettingsWindow
import Testing

@testable import bae
@testable import baeAppTestSupport

extension FakeApp {
    /// The app's delegate with this fake core's library open, as it is once
    /// the app has opened a library: the windows built over it show the
    /// library and run the app's own actions. They copy to `pasteboard`. A
    /// library the app opens after this one has the transfers and storage that
    /// `transfers` gives its id.
    func appDelegate(
        pasteboard: NSPasteboard = .general,
        transfers: @escaping @Sendable (String) -> FakeTransfers.Fixture = {
            _ in .init()
        }
    ) -> AppDelegate {
        let host = host
        let wiring = host.wiring(transfers: transfers)
        let delegate = AppDelegate.overFake(
            host,
            wiring: wiring,
            restoresPlaybackOnLaunch: false,
            scannerCamera: { _ in .unavailable },
            openLocalHandle: wiring.openHandle,
            pasteboard: pasteboard
        )
        // The app opens a library with its own store, whose errors the
        // windows' alerts show.
        delegate.uiStore = service.mainAppMenuTarget.uiStore
        delegate.librarySession = LibrarySession(service: service)
        delegate.screen = .home
        delegate.followLibraryName(of: service)
        return delegate
    }
}

extension AppDelegate {
    /// Chooses the library titled `title` in File ▸ Open Library.
    func chooseFromOpenLibrary(_ title: String) throws {
        let menu = openLibraryMenu.menu
        let item = try #require(
            menu.item(withTitle: title),
            "Open Library lists \(menu.items.map(\.title))"
        )
        // The item's action goes to NSApp's delegate, which in a test is the
        // test host's own, so it goes to the delegate under test instead.
        item.target = self
        menu.update()
        try #require(item.isEnabled, "\(title) is not enabled")
        menu.performActionForItem(at: menu.index(of: item))
    }
}
