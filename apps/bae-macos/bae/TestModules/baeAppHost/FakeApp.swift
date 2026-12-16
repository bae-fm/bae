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
    private init(
        albums: [FakeAlbumPage],
        people: FakePeopleState?,
        cover: Data?,
        history: FakeHistory?,
        recordedStorage: BridgeRecordedStorage?,
        restoreCode: BridgeRestoreCodeShare?,
        searchResults: [String: BridgeSearchResults],
        searchClock: any Clock<Duration>
    ) {
        let handle = FakeAppHandle(
            albumRows: albums.map(\.appearance),
            albumPages: albums,
            searchResults: searchResults,
            people: people,
            coverBytes: cover,
            history: history,
            restoreCode: restoreCode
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
            seed: .withStorage(recordedStorage),
            host: FakeBridgeHost(line: handle.line),
            holding: nil,
            searchClock: searchClock
        )
        service.wireUp()
    }

    /// Runs `body` over the app's service on a fake core whose grid lists
    /// `albums`, whose History lists `history` and whose Sync page shows
    /// `recordedStorage` and `restoreCode`. Gives the media controls
    /// back once it returns.
    static func with<Result>(
        albums: [FakeAlbumPage],
        people: FakePeopleState? = nil,
        cover: Data? = nil,
        history: FakeHistory? = nil,
        recordedStorage: BridgeRecordedStorage? = nil,
        restoreCode: BridgeRestoreCodeShare? = nil,
        searchResults: [String: BridgeSearchResults] = [:],
        searchClock: any Clock<Duration> = ContinuousClock(),
        _ body: (FakeApp) async throws -> Result
    ) async throws -> Result {
        let app = FakeApp(
            albums: albums,
            people: people,
            cover: cover,
            history: history,
            recordedStorage: recordedStorage,
            restoreCode: restoreCode,
            searchResults: searchResults,
            searchClock: searchClock
        )
        defer {
            app.service.deactivateMediaControls()
            app.line.close()
        }
        return try await body(app)
    }

    /// The answers the fake core owes, which `Wait.untilSettled(window:fake:)`
    /// hands on.
    var line: OwedAnswers { handle.line }
}
