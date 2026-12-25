@testable import BaeKitServices
@testable import BaeKitStore
import Foundation
import SwiftUI
import UIKit

@testable import BaeKit
@testable import IosPlayback
@testable import IosServices
@testable import IosSession
@testable import ShotsHarness

/// The open library a board scene draws its screen in, as the app's
/// `LibraryOpenScreen` draws it: in a navigation stack, under playback's and the session's
/// alerts, with the environment an open library gives its screens. Its
/// reads answer with fixed rows the scene sets (`library`), and its stores
/// hold what the board shows: the track playing in the bar (`playing()`),
/// what sync does, the person, the launch's problems, and the settings
/// and the pin queue the Settings and Pinning screens read (`settings`).
///
/// A scene sets up its library, then builds its screen with `stage`, which
/// is ready once every read the scene waits for (`awaited`) has handed its
/// first answer on to the screen, and every picture asked for has loaded.
@MainActor
final class ShotLibrary {
    /// The reads and pictures asked for and not yet handed on.
    let answers = UnansweredCount()
    let images = BoardArtwork.store()
    let playbackStore: PlaybackStore
    var syncActivity = SyncActivityStore()
    /// How the library syncs, as the Sync page's status reads it.
    var syncStatus = SyncStatusStore()
    /// The library's sync calls; a scene of the Sync page answers the
    /// restore code from here.
    var sync = Sync.stub()
    let castStore = CastStore()
    /// The library's queue commands and its upcoming list; a scene of the
    /// queue sets the list the sheet reads.
    var queue = Queue.stub()
    /// Which playback screens are open: a scene opens the Play on sheet
    /// through it, so the refusal alert gives way to the sheet that says
    /// the refusal itself.
    let screens = PlaybackScreens()
    var castStart = CastStart.stub()
    let messages = SessionMessages()
    var membership = MembershipStore.stub(people: BoardLibrary.ana, selfIsAdmin: true)
    /// The Settings and Pinning screens' reads, which answer nothing until
    /// the scene sets what its screen shows.
    var settings = BoardSettings.calls()
    /// What this iPhone keeps, which answers nothing until the scene sets
    /// what its screen shows.
    var deviceStorage = BoardSettings.storage()
    /// The library's reads; each list or page a scene shows answers here.
    /// The open library's settings.
    let configStore = ConfigStore(
        config: Config(bridge: BoardConfig.homeMusic),
        saving: BoardConfig.saving,
        recorded: BoardConfig.recordedStorage
    )
    /// This iPhone's library setup and removals, which the app's window
    /// gives the open library's screens as it does the welcome's.
    let iPhone = ShotWelcome(libraries: BoardLibrary.libraries)
    var library = Library()
    /// The reads of the Details page and of a track's Credits.
    var albumDetailsReads = AlbumDetailsReads()
    /// The read of a release's storage.
    var storageReads = StorageReads()
    /// The reads, writes and sources of a person's editor and merge.
    var personEditorReads = PersonEditorReads()
    var personWrites = PersonWrites()
    var personSources = PersonSources()
    /// The bytes of each release a pin downloads, which a pin control
    /// draws.
    var downloadStore = DownloadStore()
    var launchProblems = LaunchProblems.none
    /// What the Libraries screen lists, and whether the scene waits for it.
    private var libraries: (listed: [BridgeLibrary], answer: LockedCount)?

    /// The track the bar plays once the scene plays.
    private let track: BoardAlbum.Playing

    /// The id of the track the bar plays, which the scene's track lists mark.
    var playingTrackId: String { track.trackId }

    /// A library whose bar plays `track`, Low Tide Hours unless the scene
    /// names another, `elapsed` seconds in: 1:42 unless the scene says.
    init(elapsed: Int64 = 102, track: BoardAlbum.Playing = .lowTideHours) {
        self.track = track
        playbackStore = PlaybackStore()
        // The line stands, so each shot draws the same place.
        playbackStore.applyTimeline(
            BridgePlaybackTimeline(
                library: BridgeTimelinePoint(
                    trackId: track.trackId,
                    positionMs: elapsed * 1000,
                    durationMs: track.durationMs,
                    moving: false,
                    atMs: 0,
                    seeks: 0
                ),
                preview: nil
            )
        )
    }

    /// The scene's track playing in the bar, with its cover or without.
    func playing(cover: Bool = true) {
        playbackStore.apply(.playing(track: BoardAlbum.playingTrack(track, cover: cover)))
    }

    /// `list`, which the scene waits for until its first rows reach the
    /// screen.
    func awaited<Row: Sendable>(
        _ list: BridgeListQueries<Row>
    ) -> BridgeListQueries<Row> {
        let answer = FirstAnswer(answers)
        return BridgeListQueries(
            view: { first, last in
                let view = try list.view(first, last)
                return ListViewQuery(
                    setVisible: view.setVisible,
                    values: answer.counting(view.values),
                    opened: view.opened
                )
            },
            count: list.count,
            sections: list.sections
        )
    }

    /// `values`, a live read the scene waits for until its first answer
    /// reaches the screen.
    func awaited<Value: Sendable>(_ values: PulledValues<Value>) -> PulledValues<Value> {
        FirstAnswer(answers).counting(values)
    }

    /// `detail`, which the scene waits for until its first answer reaches
    /// the screen.
    func awaited<Value: Sendable, Id: Hashable & Sendable>(
        _ detail: KeyedDetailQuery<Value, Id>
    ) -> KeyedDetailQuery<Value, Id> {
        KeyedDetailQuery(
            setId: detail.setId,
            values: FirstAnswer(answers).counting(detail.values)
        )
    }

    /// A page read whose every id fails with `error`, which the scene
    /// waits for until the failure reaches the screen.
    func failing<Value: Sendable, Id: Hashable & Sendable>(
        _ error: BridgeError
    ) -> KeyedDetailQuery<Value, Id> {
        let requests = FixedRequests<Id>(answers: answers)
        return awaited(
            KeyedDetailQuery(
                setId: { requests.request($0) },
                values: PulledValues(
                    read: {
                        _ = try await requests.take()
                        throw error
                    },
                    cancel: { requests.close() }
                )
            )
        )
    }

    /// List `libraries` as this iPhone's, which the scene waits for until
    /// the Libraries screen has asked for them.
    func listing(_ libraries: [BridgeLibrary]) {
        answers.change(by: 1)
        self.libraries = (libraries, LockedCount())
    }

    /// `value`, a call the scene waits for until it has answered.
    func awaited<Value: Sendable>(
        _ value: @escaping @Sendable () async throws -> Value
    ) -> @Sendable () async throws -> Value {
        let answers = answers
        answers.change(by: 1)
        let answered = LockedCount()
        return {
            let answer = try await value()
            if answered.increment() == 1 {
                answers.change(by: -1)
            }
            return answer
        }
    }

    /// `value`, answered once to the screen that reads it, which the scene
    /// waits for until it reaches the screen.
    func awaited<Value: Sendable>(
        _ value: Value
    ) -> @MainActor @Sendable () -> PulledValues<Value> {
        let values = FirstAnswer(answers).counting(.fixed(value))
        return { values }
    }

    /// `screen` in this library, with `covering` over the whole stack as the
    /// open library draws the full player, ready once the scene's reads and
    /// pictures have answered and `isReady` holds, and drawn once `isDrawn`
    /// holds.
    func stage(
        _ screen: some View,
        covering: AnyView? = nil,
        isReady: @escaping @MainActor () -> Bool = { true },
        isDrawn: @escaping @MainActor (UIView) -> Bool = { _ in true }
    ) -> ShotStage {
        let answers = answers
        let images = images
        let downloadStore = downloadStore
        let defaults = BoardSettings.defaults()
        return ShotStage(
            NavigationStack { screen }
                .environment(\.openLibraryRoute, OpenLibraryRoute { _ in })
                .defaultAppStorage(defaults)
                .accessibilityHidden(covering != nil)
                .overlay { covering }
                .overlay {
                    IosSidePauseContainer()
                    CastRefusalAlertContainer()
                    PlayFailureAlertContainer()
                    SessionAlertContainer()
                }
                .environment(screens)
                .environment(castStart)
                .environment(Cast.stub())
                .environment(library)
                .environment(albumDetailsReads)
                .environment(storageReads)
                .environment(personEditorReads)
                .environment(personWrites)
                .environment(personSources)
                .environment(images)
                .environment(playbackStore)
                .environment(castStore)
                .environment(syncActivity)
                .environment(syncStatus)
                .environment(configStore)
                .environment(iPhone.setup)
                .environment(iPhone.removals)
                .environment(iPhone.bugReports)
                .environment(membership)
                .environment(messages)
                .environment(Playback.stub())
                .environment(queue)
                .environment(sync)
                .environment(Downloads.stub())
                .environment(downloadStore)
                .environment(settings)
                .environment(deviceStorage)
                .environment(\.launchProblems, launchProblems)
                .environment(\.sessionActions, sessionActions),
            isReady: {
                answers.value == 0 && images.unansweredImages == 0 && isReady()
            },
            isDrawn: isDrawn
        )
    }

    /// What the scene's screens ask of the session: the Libraries screen
    /// lists the libraries the scene sets, which it waits for.
    private var sessionActions: SessionActions {
        let answers = answers
        let libraries = libraries
        return SessionActions(
            listLibraries: {
                guard let libraries else {
                    preconditionFailure("a scene lists the libraries it shows")
                }
                if libraries.answer.increment() == 1 {
                    answers.change(by: -1)
                }
                return .stub(libraries.listed)
            },
            switchLibrary: { _ in },
            prepareDeviceReset: {
                preconditionFailure("a scene resets no library")
            },
            resetDevice: { _ in },
            restoreFromCode: {},
            leaveLibrary: {},
            signInAgain: { _ in
                preconditionFailure("a scene signs in to no provider")
            }
        )
    }
}

/// One read a scene waits for, counted in `answers` from when the scene
/// asks for it until its first value or failure has reached the screen: a
/// screen pulls each value and hands it on before it pulls the next, so the
/// second pull of any of the read's subscriptions marks the first answer
/// handed on.
final class FirstAnswer: Sendable {
    private let answers: UnansweredCount
    private let handedOn = LockedCount()

    init(_ answers: UnansweredCount) {
        self.answers = answers
        answers.change(by: 1)
    }

    /// `values`, whose second pull counts this read answered.
    func counting<Value: Sendable>(
        _ values: PulledValues<Value>
    ) -> PulledValues<Value> {
        let pulls = LockedCount()
        return PulledValues(
            read: {
                if pulls.increment() == 2, self.handedOn.increment() == 1 {
                    self.answers.change(by: -1)
                }
                return try await values.next()
            },
            cancel: { try await values.cancel() }
        )
    }
}

/// A count that pulls on any thread add to.
final class LockedCount: @unchecked Sendable {
    private let lock = NSLock()
    private var count = 0

    /// Add one, and return the count it makes.
    func increment() -> Int {
        lock.withLock {
            count += 1
            return count
        }
    }
}
