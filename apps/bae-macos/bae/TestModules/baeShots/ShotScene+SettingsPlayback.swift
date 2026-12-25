import BaeKit
import BaeKitServices
import BaeKitViews
import ScratchDefaults
import SwiftUI

@testable import ComponentShots
@testable import MacServices
@testable import NowPlaying
@testable import SettingsWindow
@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    /// The Playback pane over the Settings window: with Play on other
    /// devices off (`mac.settings.playback`), then its Play on group as the
    /// boards `mac.settings.playback.receivers-*` and `receiver-*` draw it:
    /// the receivers found, the search before the first answer, Kitchen
    /// once it has held bae's request for its owner, the ⋯ menu of the
    /// receiver playing open, and its details popover.
    static var settingsPlaybackScenes: [ShotScene] {
        [
            ShotScene(
                id: "mac.settings.playback",
                size: CGSize(width: 690, height: 600),
                frame: .window(title: "Settings", titleBar: .hidden)
            ) {
                playbackStage(
                    receivers: [],
                    playsOnOtherDevices: false
                ) { $0 }
            },
            ShotScene(
                id: "mac.settings.playback.receivers-found",
                size: CGSize(width: 690, height: 830),
                frame: .window(title: "Settings", titleBar: .hidden)
            ) {
                playbackStage(receivers: foundReceivers) { $0 }
            },
            ShotScene(
                id: "mac.settings.playback.receivers-looking",
                size: CGSize(width: 690, height: 830),
                frame: .window(title: "Settings", titleBar: .hidden)
            ) {
                playbackStage(
                    receivers: []
                ) { $0 }
            },
            ShotScene(
                id: "mac.settings.playback.receivers-owner-deciding",
                size: CGSize(width: 690, height: 830),
                frame: .window(title: "Settings", titleBar: .hidden)
            ) {
                playbackStage(
                    receivers: foundReceivers,
                    start: CastStart.drawn(
                        connecting: CastStart.Connecting(
                            receiver: foundReceivers[1].receiver,
                            ownerDeciding: true
                        )
                    )
                ) { $0 }
            },
            ShotScene(
                id: "mac.settings.playback.receiver-menu",
                size: CGSize(width: 690, height: 830),
                frame: .window(title: "Settings", titleBar: .hidden)
            ) {
                playbackStage(receivers: foundReceivers) { window in
                    ZStack(alignment: .topTrailing) {
                        window
                        MacMenuInPlace {
                            MacMenuItem("Details…") {}
                            MacMenuItem("Disconnect") {}
                        }
                        .padding(.top, 576)
                        .padding(.trailing, 30)
                    }
                }
            },
            ShotScene(
                id: "mac.settings.playback.receiver-details",
                size: CGSize(width: 690, height: 830),
                frame: .window(title: "Settings", titleBar: .hidden)
            ) {
                playbackStage(receivers: foundReceivers) { window in
                    OverWindow.popover(
                        CastReceiverDetails(receiver: livingRoom),
                        top: 560,
                        trailing: 12,
                        over: window
                    )
                }
            },
        ]
    }

    /// The receiver playback is on, as the boards name it.
    private static let livingRoom = BridgeCastReceiver(
        id: "cast-living-room",
        name: "Living Room",
        kind: .cast,
        model: "Google Nest Audio",
        address: "192.168.1.42",
        takesVolume: true
    )

    /// The receivers the boards list: Living Room playing, then the rest.
    private static let foundReceivers = listedReceivers(
        casting: livingRoom,
        found: [
            BridgeCastReceiver(
                id: "airplay-kitchen",
                name: "Kitchen",
                kind: .airPlay,
                model: "HomePod mini",
                address: "192.168.1.63",
                takesVolume: true
            ),
            BridgeCastReceiver(
                id: "upnp-den",
                name: "Den receiver",
                kind: .dlna,
                model: nil,
                address: "192.168.1.57",
                takesVolume: true
            ),
        ]
    )

    /// The Playback pane with pausing between sides on and restoring on
    /// launch on, and Play on other devices on unless `playsOnOtherDevices`
    /// is false, as the boards draw it, with `start`'s cast connecting.
    /// `over` lays what a board adds over the window.
    private static func playbackStage<Over: View>(
        receivers: [BridgeListedCastReceiver],
        playsOnOtherDevices: Bool = true,
        start: CastStart = .stub(),
        over: @MainActor (AnyView) -> Over
    ) -> ShotStage {
        let castStore = CastStore()
        castStore.receivers = receivers
        castStore.listsNothing = receivers.isEmpty
        if let device = receivers.first(where: \.isCasting)?.receiver {
            castStore.applyStatus(.on(device: device))
        }
        let defaults = ScratchDefaults()
        defaults.set(true, forKey: "persistPlayback")
        let window = SettingsWindowShot(
            on: .playback,
            page: MacSettingsPlayback()
                .defaultAppStorage(defaults)
                .environment(Playback.stub())
                .environment(Cast.stub())
                .environment(castStore)
                .environment(start)
                .environment(
                    PreviewData.makeConfigStore(
                        libraryFullWidth: false,
                        pauseBetweenSides: true,
                        castEnabled: playsOnOtherDevices
                    )
                )
                .environment(UiStore())
        )
        return ShotStage(over(AnyView(window)))
    }
}
