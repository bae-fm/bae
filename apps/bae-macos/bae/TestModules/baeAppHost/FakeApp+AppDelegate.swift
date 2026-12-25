import BaeKit
import BaeKitServices
import FakeCore
import SettingsWindow

@testable import bae
@testable import baeAppTestSupport

extension FakeApp {
    /// The app's delegate with this fake core's library open, as it is once
    /// the app has opened a library: the windows built over it show the
    /// library and run the app's own actions. A library the app opens after
    /// this one has the transfers and storage that `transfers` gives its id.
    func appDelegate(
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
            openLocalHandle: wiring.openHandle
        )
        // The app opens a library with its own store, whose errors the
        // windows' alerts show.
        delegate.uiStore = service.mainAppMenuTarget.uiStore
        delegate.librarySession = .open(service)
        delegate.screen = .home
        delegate.followLibraryName(of: service)
        return delegate
    }
}
