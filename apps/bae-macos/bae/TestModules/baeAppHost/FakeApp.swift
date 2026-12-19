import AppKit
import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import FakeCore
import SwiftUI
import Testing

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
    let host: FakeBridgeHost
    /// The service the screens read.
    let service: bae.AppService
    /// The stack that the windows' alerts and layers sit on.
    let modalWindows: ModalWindows

    private init(
        handle: FakeAppHandle,
        config: BridgeConfig?,
        seed: LibrarySessionSeed,
        importListDefaults: UserDefaults,
        searchClock: any Clock<Duration>
    ) {
        self.handle = handle
        host = FakeBridgeHost(line: handle.line)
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
            config: config ?? .fake(),
            seed: seed,
            host: host,
            unanswered: handle.line.unanswered,
            importListDefaults: importListDefaults,
            searchClock: searchClock
        )
    }

    /// Runs `body` over the app's service on a fake core whose grid lists
    /// `albums`, whose History lists `history` and whose Sync page shows
    /// `recordedStorage` and `restoreCode`. Gives the media controls
    /// back once it returns.
    static func with<Result>(
        albums: [FakeAlbumPage],
        people: FakePeopleState? = nil,
        cover: Data? = nil,
        albumChange: FakeAlbumChange? = nil,
        gallery: (
            @Sendable (BridgeReleaseGalleryRequest) -> BridgeReleaseGallery
        )? = nil,
        history: FakeHistory? = nil,
        recordedStorage: BridgeRecordedStorage? = nil,
        restoreCode: BridgeRestoreCodeShare? = nil,
        searchResults: [String: BridgeSearchResults] = [:],
        searchClock: any Clock<Duration> = ContinuousClock(),
        config: BridgeConfig? = nil,
        seed: LibrarySessionSeed? = nil,
        playlists: FakePlaylistState? = nil,
        playAnswer: BridgePlaybackValues? = nil,
        prepare: (FakeApp) -> Void = { _ in },
        _ body: (FakeApp) async throws -> Result
    ) async throws -> Result {
        let seed = seed ?? .withStorage(recordedStorage)
        let handle = FakeAppHandle(
            albumRows:
                albums.filter { $0.release.id == $0.album.primaryReleaseId }
                .map(\.appearance),
            albumPages: albums,
            searchResults: searchResults,
            people: people,
            playAnswer: playAnswer,
            coverBytes: cover,
            albumChange: albumChange,
            gallery: gallery,
            history: history,
            restoreCode: restoreCode,
            playlists: playlists,
            settings: config.map {
                FakeSettingsSeed(config: $0, saving: seed.saving)
            }
        )
        return try await with(
            handle: handle,
            config: config,
            seed: seed,
            searchClock: searchClock,
            prepare: prepare,
            body
        )
    }

    /// Runs a test with an app service over the handle its fixture configured.
    static func with<Result>(
        handle: FakeAppHandle,
        config: BridgeConfig? = nil,
        seed: LibrarySessionSeed = .withStorage(nil),
        searchClock: any Clock<Duration> = ContinuousClock(),
        prepare: (FakeApp) -> Void = { _ in },
        _ body: (FakeApp) async throws -> Result
    ) async throws -> Result {
        let suite = "ImportListTests.\(UUID().uuidString)"
        let defaults = try #require(UserDefaults(suiteName: suite))
        defer { defaults.removePersistentDomain(forName: suite) }
        let app = FakeApp(
            handle: handle,
            config: config,
            seed: seed,
            importListDefaults: defaults,
            searchClock: searchClock
        )
        prepare(app)
        app.service.wireUp()
        defer {
            app.service.deactivateMediaControls()
            app.line.close { message in Issue.record("\(message)") }
        }
        return try await body(app)
    }

    /// The answers the fake core owes, which `Wait.untilSettled(window:fake:)`
    /// hands on.
    var line: OwedAnswers { handle.line }
}
