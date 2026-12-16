import AppKit
import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import FakeCore
import SwiftUI

@testable import MacServices
@testable import ShotsHarness
@testable import bae
@testable import baeAppTestSupport
@testable import baeTestSupport

/// The app's service over a fake core, which a test shows in a window of its
/// own: the library of `albums` opens as the app opens a library, with every
/// read owing its first value, and the test's wait for the app to settle hands
/// the answers on one at a time (`Wait.untilSettled(window:fake:)`). The
/// started bae, and the library it opened, stay as they are.
@MainActor
final class FakeApp {
    /// The fake core, whose call log the test reads.
    let handle: FakeAppHandle
    /// The service the screens read.
    let service: bae.AppService
    /// The stack that the windows' alerts and layers sit on.
    let modalWindows: ModalWindows

    /// The app's service over a fake core whose grid lists `albums`, each with
    /// the page its card opens, and whose covers are the picture `cover`.
    private init(albums: [FakeAlbumPage], cover: Data?) {
        let handle = FakeAppHandle(
            albumRows: albums.map(\.appearance),
            albumPages: albums,
            coverBytes: cover
        )
        self.handle = handle
        let bugReports = BugReports.recording()
        modalWindows = ModalWindows(bugReporter: bugReports)
        service = bae.AppService(
            appHandle: handle,
            mediaControlService: MediaControlService(),
            diagnostics: configureDiagnostics(
                config: .disabled,
                bugReporter: RecordingBugReporter()
            ),
            bugReports: bugReports,
            uiStore: UiStore(),
            config: .fake(),
            seed: .fake,
            host: FakeBridgeHost(line: handle.line),
            holding: nil
        )
        service.wireUp()
    }

    /// Runs `body` over the app's service on a fake core whose grid lists
    /// `albums`, and gives the media controls back once it returns.
    static func with<Result>(
        albums: [FakeAlbumPage],
        cover: Data? = nil,
        _ body: (FakeApp) async throws -> Result
    ) async throws -> Result {
        let app = FakeApp(albums: albums, cover: cover)
        defer { app.service.deactivateMediaControls() }
        return try await body(app)
    }

    /// The answers the fake core owes, which `Wait.untilSettled(window:fake:)`
    /// hands on.
    var line: OwedAnswers { handle.line }

    /// `view` with what the app installs in its views' environment over this
    /// service, and what `surroundings` adds to it.
    func install(
        _ view: some View,
        in surroundings: AppHostedWindow.Surroundings
    ) -> AnyView {
        AppHost.installed(view, in: surroundings, over: service)
    }
}
