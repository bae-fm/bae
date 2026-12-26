@testable import BaeKitServices
@testable import BaeKitStore
import SwiftUI
import UIKit

@testable import BaeKit
@testable import IosLibrary
@testable import IosPlayback
@testable import IosServices
@testable import ShotsHarness

extension ShotScene {
    /// The playback boards that are not the bar's first four states
    /// (`ios.playback.`): the bar at the end of a side, playing on a
    /// receiver, the Play on sheet, the pairing sheet and the alerts for a
    /// cast that failed, the full player and the queue, each over the
    /// library screen with the boards' track in the bar.
    static var playbackScenes: [ShotScene] {
        [
            ShotScene(id: "ios.playback.bar.side-ended") {
                let shot = albumsLibrary(BoardLibrary.albums, playing: false)
                shot.playbackStore.apply(
                    .paused(
                        track: BoardAlbum.playingTrack(),
                        reason: .sideEnded(
                            prompt: BridgeSidePausePrompt(
                                id: "side-pause",
                                ended: .sided(sideLetter: "A"),
                                countdown: BridgeCountdown(
                                    key: "core.playback.pause.side_ended.countdown",
                                    until: BaeShotLook.clock.addingTimeInterval(11.95)
                                )
                            )
                        )
                    )
                )
                return libraryStage(shot) { $0 }
            },
            ShotScene(id: "ios.playback.casting") {
                let shot = albumsLibrary(BoardLibrary.albums)
                shot.castStore.applyStatus(.on(device: BoardSettings.livingRoom))
                return libraryStage(shot) { $0 }
            },
            ShotScene(id: "ios.playback.cast-picker") {
                playOnSheet(castStart: .stub())
            },
            ShotScene(id: "ios.playback.cast-picker.owner-deciding") {
                playOnSheet(
                    castStart: .drawn(
                        connecting: CastStart.Connecting(
                            receiver: BoardPlayback.kitchen,
                            ownerDeciding: true
                        )
                    )
                )
            },
            ShotScene(id: "ios.playback.cast-pin") {
                pairingSheet(BoardPlayback.pinRequest(), typed: "48", overPicker: true)
            },
            ShotScene(id: "ios.playback.cast-pin.over-app") {
                pairingSheet(BoardPlayback.pinRequest(), typed: "48", overPicker: false)
            },
            ShotScene(id: "ios.playback.cast-pin.pairing") {
                pairingSheet(
                    BoardPlayback.pinRequest(),
                    typed: "4821",
                    overPicker: true,
                    pairing: true
                )
            },
            ShotScene(id: "ios.playback.cast-pin.wrong-code") {
                pairingSheet(
                    BoardPlayback.pinRequest(lastTry: .wrongCode),
                    typed: "4821",
                    overPicker: true
                )
            },
            ShotScene(id: "ios.playback.cast-pin.password") {
                pairingSheet(BoardPlayback.passwordRequest, typed: "gardenwall", overPicker: true)
            },
            // The refusal in the Play on sheet, which says it itself.
            ShotScene(id: "ios.playback.cast-pin.refused") {
                let shot = albumsLibrary(BoardLibrary.albums)
                shot.configStore.config = BoardSettings.config(castEnabled: true)
                shot.castStart = .drawn(refusal: BoardPlayback.kitchenRefusal)
                shot.castStore.receivers = BoardPlayback.foundReceivers
                shot.castStore.listsNothing = false
                openCastPicker(shot.screens)
                return libraryStage(shot, sheets: 1) { screen in
                    screen.sheet(isPresented: .constant(true)) { IosPlaybackCastPicker() }
                }
            },
            // The refusal as an alert over the library, while the sheet is closed.
            ShotScene(id: "ios.playback.cast-pin.refused-alert") {
                let shot = albumsLibrary(BoardLibrary.albums)
                shot.castStart = .drawn(refusal: BoardPlayback.kitchenRefusal)
                return libraryStage(shot) { $0 }
            },
            ShotScene(id: "ios.playback.cast-pin.pairing-lost") {
                let shot = albumsLibrary(BoardLibrary.albums)
                shot.playbackStore.failure = .audioOutput(
                    problem: .airPlayPairingLost(receiver: BoardPlayback.kitchen)
                )
                return libraryStage(shot) { $0 }
            },
            ShotScene(id: "ios.playback.full-player") {
                fullPlayer(albumsLibrary(BoardLibrary.albums, readsPlaylists: true))
            },
            ShotScene(id: "ios.playback.full-player.more", touches: "More") {
                fullPlayer(albumsLibrary(BoardLibrary.albums, readsPlaylists: true))
            },
            ShotScene(id: "ios.playback.full-player.no-volume") {
                let shot = albumsLibrary(BoardLibrary.albums, readsPlaylists: true)
                shot.castStore.applyStatus(.on(device: BoardPlayback.livingRoomWithoutVolume))
                return fullPlayer(shot)
            },
            ShotScene(id: "ios.playback.full-player.track-removed") {
                let shot = albumsLibrary(BoardLibrary.albums, playing: false, readsPlaylists: true)
                shot.playbackStore.apply(
                    .playing(
                        track: BridgeNowPlayingTrack(
                            track: BoardAlbum.playingTrack().track,
                            display: .removed
                        )
                    )
                )
                return fullPlayer(shot)
            },
            ShotScene(id: "ios.playback.queue") {
                queueSheet(
                    upNext: BoardPlayback.upNext,
                    playingFrom: BoardPlayback.playingFrom,
                    readsFailing: false
                )
            },
            ShotScene(
                id: "ios.playback.queue.track-menu",
                touches: [.hold("Margins, Mara Quill, Northbound, 4:55")]
            ) {
                queueSheet(
                    upNext: BoardPlayback.upNext,
                    playingFrom: BoardPlayback.playingFrom,
                    readsFailing: false,
                    detent: .large
                )
            },
            // The first two tracks of what's playing from read, then the read
            // fails.
            ShotScene(id: "ios.playback.queue.failed") {
                queueSheet(
                    upNext: [],
                    playingFrom: Array(BoardPlayback.playingFrom.prefix(2)),
                    readsFailing: true
                )
            },
        ]
    }

    /// The library screen in `shot`, with what `over` presents over it, drawn
    /// once a field in it has the focus when `focusing`, and once `sheets`
    /// sheets are up, one over the other; `covering` is drawn over the whole
    /// stack.
    private static func libraryStage<Over: View>(
        _ shot: ShotLibrary,
        focusing: Bool = false,
        sheets: Int = 0,
        covering: AnyView? = nil,
        isReady: @escaping @MainActor () -> Bool = { true },
        over: (IosLibraryScreenContainer) -> Over
    ) -> ShotStage {
        shot.stage(
            over(IosLibraryScreenContainer(browse: LibraryBrowse())),
            covering: covering,
            isReady: isReady,
            isDrawn: { view in
                (!focusing || view.windowHoldsFocus) && view.windowPresentsSheets(sheets)
            }
        )
    }

    /// Opens the Play on sheet's state in `screens`, from the presented full
    /// player that offers the sheet.
    private static func openCastPicker(_ screens: PlaybackScreens) {
        screens.openFullPlayer()
        screens.fullPlayerDidAppear()
        screens.setCastPickerOpen(true)
    }

    /// The Play on sheet over the library, while Living Room plays and
    /// Kitchen and Den receiver are found, with `castStart` as the cast
    /// last started.
    private static func playOnSheet(castStart: CastStart) -> ShotStage {
        let shot = albumsLibrary(BoardLibrary.albums)
        shot.configStore.config = BoardSettings.config(castEnabled: true)
        shot.castStart = castStart
        shot.castStore.applyStatus(.on(device: BoardSettings.livingRoom))
        shot.castStore.receivers = BoardSettings.receivers
        shot.castStore.listsNothing = false
        openCastPicker(shot.screens)
        return libraryStage(shot, sheets: 1) { screen in
            screen.sheet(isPresented: .constant(true)) { IosPlaybackCastPicker() }
        }
    }

    /// The pairing sheet asking `request` of Kitchen with `typed` in its
    /// field, with Pairing… once `pairing`: over the Play on sheet, which
    /// lists the receivers while Kitchen connects, or over the library alone.
    private static func pairingSheet(
        _ request: BridgeAirPlayCodeRequest,
        typed: String,
        overPicker: Bool,
        pairing: Bool = false
    ) -> ShotStage {
        let shot = albumsLibrary(BoardLibrary.albums)
        shot.configStore.config = BoardSettings.config(castEnabled: true)
        shot.castStart = .drawn(
            connecting: CastStart.Connecting(receiver: BoardPlayback.kitchen, ownerDeciding: false)
        )
        let sheet = CastStart.CodeSheet.drawn(request, of: BoardPlayback.kitchen, pairing: pairing)
        let pin = IosPlaybackCastPin(sheet: sheet, typed: typed)
        if overPicker {
            shot.castStore.receivers = BoardPlayback.foundReceivers
            shot.castStore.listsNothing = false
            openCastPicker(shot.screens)
        }
        return libraryStage(shot, focusing: !pairing, sheets: overPicker ? 2 : 1) { screen in
            screen.sheet(isPresented: .constant(true)) {
                if overPicker {
                    IosPlaybackCastPicker()
                        .sheet(isPresented: .constant(true)) { pin }
                }
                else {
                    pin
                }
            }
        }
    }

    /// The full player over the library, with the volume at 70 percent and
    /// repeat off, and Play on other devices on.
    static func fullPlayer(_ shot: ShotLibrary) -> ShotStage {
        shot.configStore.config = BoardSettings.config(castEnabled: true)
        shot.playbackStore.applyLevel(volume: 0.7, isMuted: false)
        shot.playbackStore.applyQueueStatus(
            BridgeQueueStatus(
                context: nil,
                shuffled: false,
                repeatMode: .off,
                hasNext: false,
                hasPrevious: false,
                upNextCount: 0,
                isEmpty: true
            )
        )
        shot.screens.openFullPlayer()
        return libraryStage(shot) { screen in
            screen.modifier(IosFullPlayerContainer(animates: false))
        }
    }

    /// The queue sheet at the board's `detent`, with the playing track, `upNext`
    /// and the tracks of Low Tide Hours it plays from, `playingFrom`; when
    /// `readsFailing`, the rows of the tail read first and the read of the
    /// rest then fails.
    private static func queueSheet(
        upNext: [BridgeQueueEntry],
        playingFrom: [BridgeQueueEntry],
        readsFailing: Bool,
        detent: PresentationDetent = .medium
    ) -> ShotStage {
        let shot = albumsLibrary(BoardLibrary.albums, readsPlaylists: true)
        let store = shot.playbackStore
        store.applyUpNext(upNext)
        store.applyQueueStatus(
            BridgeQueueStatus(
                context: BridgePlaybackContext(kind: .release, sourceTitle: nil),
                shuffled: false,
                repeatMode: .off,
                hasNext: true,
                hasPrevious: false,
                upNextCount: UInt32(upNext.count),
                isEmpty: false
            )
        )
        let tail =
            readsFailing
            ? BridgeListQueries<BridgeQueueEntry>
                .failingAfterFirstRows(
                    playingFrom,
                    BridgeError.Diagnostic(category: .database, detail: "queue tail read closed")
                )
            : .fixed(playingFrom, answers: shot.answers)
        shot.queue = Queue(upcomingQueries: { _ in tail })
        let last = playingFrom.count - 1
        return libraryStage(
            shot,
            sheets: 1,
            isReady: {
                store.upcomingStackCount == playingFrom.count
                    && store.upcomingItem(at: last) != nil
                    && (!readsFailing || store.upcomingFailure != nil)
            }
        ) { screen in
            screen.sheet(isPresented: .constant(true)) {
                IosPlaybackQueue().presentationDetents([detent])
            }
        }
    }
}

extension BridgeListQueries where Row: Identifiable {
    /// A list of `rows` whose view delivers them once, and fails with `error`
    /// at its next read, as a read of the rest does after the first rows.
    static func failingAfterFirstRows(
        _ rows: [Row],
        _ error: any Error & Sendable
    ) -> BridgeListQueries<Row> {
        let list = BridgeListQueries<Row>.fixed(rows, answers: UnansweredCount())
        return BridgeListQueries<Row>(
            view: { shown in
                let asked = shown.positions
                let reads = LockedCount()
                return ListViewQuery(
                    setVisible: { _ in },
                    values: PulledValues<ListViewAnswer<Row>>(
                        read: {
                            if reads.increment() == 1 {
                                return ListViewAnswer(
                                    window: Self.fixedDelivery(
                                        first: asked.lowerBound,
                                        last: asked.upperBound,
                                        rows: rows
                                    )
                                )
                            }
                            throw error
                        }
                    )
                )
            },
            count: list.count
        )
    }
}

extension UIView {
    /// Whether this view's window shows `count` sheets, one presented over
    /// the other.
    func windowPresentsSheets(_ count: Int) -> Bool {
        (window?.presentedControllers.count ?? 0) >= count
    }
}
