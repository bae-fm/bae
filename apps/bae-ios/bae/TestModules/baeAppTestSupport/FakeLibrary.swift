import BaeKit
import BaeKitServices
import BaeKitStore
import FakeCore

@testable import IosServices

/// An open library over the fake core: the iPhone's `AppService`, built over a
/// `FakeAppHandle` that owes the albums its test gives, and the fake host
/// beside it. A test hands the fake's answers on through `HostedScreen`'s
/// settle wait, one at a time, and reads the calls the screens made in
/// `line.calls`.
@MainActor
struct FakeLibrary {
    let handle: FakeAppHandle
    let host: FakeBridgeHost
    let service: IosServices.AppService
    /// The bug reports that the session made.
    let reporter: RecordingBugReporter

    /// The answers the fake owes and the calls it recorded.
    var line: OwedAnswers { handle.line }

    /// A library whose grid lists `albums`, each with the page its album
    /// opens, whose History answers `history`, whose person is the own member
    /// of `people`, and a device that lists `libraries`, over the preferences
    /// in `config`, whose library records `recordedStorage` when given, and whose picker
    /// lists `castReceivers` when given, whose works open the pages
    /// `works` give, and whose playlists are `playlists`.
    init(
        albums: [FakeAlbumPage] = [.twelveDiscs],
        history: FakeHistory = FakeHistory(plays: [], people: []),
        libraries: [BridgeLibrary] = [.fake(isActive: true)],
        people: BridgeMembersView? = nil,
        transfers: FakeTransfers.Fixture = .init(),
        recordedStorage: BridgeRecordedStorage? = nil,
        restoreCode: BridgeRestoreCodeShare? = nil,
        config: BridgeConfig = .fake(),
        castReceivers: [BridgeListedCastReceiver]? = nil,
        works: [FakeWorkPage] = [],
        playlists: FakePlaylistState? = nil
    ) {
        let line = OwedAnswers()
        let handle = FakeAppHandle(
            line: line,
            albumRows: albums.map(\.appearance),
            albumPages: albums,
            people: works.isEmpty ? nil : FakePeopleState(works: works),
            history: history,
            members: people,
            transfers: transfers,
            restoreCode: restoreCode,
            playlists: playlists
        )
        handle.fakeSettings.startWith(config)
        handle.fakePlayback.seedCastReceivers(castReceivers)
        self.init(
            handle: handle,
            libraries: libraries,
            recordedStorage: recordedStorage,
            config: config
        )
    }

    init(
        handle: FakeAppHandle,
        libraries: [BridgeLibrary] = [.fake(isActive: true)],
        recordedStorage: BridgeRecordedStorage? = nil,
        config: BridgeConfig = .fake()
    ) {
        self.handle = handle
        let line = handle.line
        host = FakeBridgeHost(line: line, libraries: libraries)
        reporter = RecordingBugReporter()
        service = IosServices.AppService(
            appHandle: handle,
            mediaControlService: MediaControlService(),
            diagnostics: configureDiagnostics(config: .disabled, bugReporter: reporter),
            bugReports: BugReports(reporter),
            config: config,
            seed: LibrarySessionSeed(
                uploadsPaused: LibrarySessionSeed.fake.uploadsPaused,
                saving: LibrarySessionSeed.fake.saving,
                recordedStorage: recordedStorage ?? LibrarySessionSeed.fake.recordedStorage
            ),
            host: host,
            unanswered: line.unanswered
        )
        let host = host
        service.wireUp(
            actions: SessionActions(
                listLibraries: {
                    line.record("listLibraries")
                    return try await host.listLibraries()
                },
                switchLibrary: { line.record("switchLibrary", $0.id) },
                prepareDeviceReset: {
                    try host.prepareDeviceReset(
                        libraryId: "library-1",
                        deviceName: "iPhone"
                    )
                },
                resetDevice: { _, _ in line.record("resetDevice") },
                restoreFromCode: { _ in line.record("restoreFromCode") },
                leaveLibrary: { line.record("leaveLibrary") },
                signInAgain: nil
            )
        )
    }
}
