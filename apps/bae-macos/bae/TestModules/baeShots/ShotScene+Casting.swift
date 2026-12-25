import BaeKit
import BaeKitServices
import BaeKitViews
import SwiftUI

@testable import ComponentShots
@testable import MacComponents
@testable import MacServices
@testable import NowPlaying
@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    /// The casting boards (`mac.playback.casting*`): the library window with
    /// "Low Tide Hours" playing on a receiver; the pairing boards
    /// (`mac.playback.cast-pin*`): the sheet that asks for an AirPlay
    /// receiver's code, and the alerts for a cast that failed, over the
    /// library window; and the Play on popover while a receiver holds the
    /// cast for its owner.
    static var castingScenes: [ShotScene] {
        [
            ShotScene(
                id: "mac.playback.cast-picker.owner-deciding",
                size: CGSize(width: 1200, height: 760),
                frame: .window(title: "bae", titleBar: .hidden)
            ) {
                let start = CastStart.drawn(connecting: kitchenOwnerDeciding)
                return libraryWindowStage(
                    castStore: receiversCastStore(),
                    held: []
                ) {
                    window in
                    AnyView(
                        OverWindow.popover(
                            MacCastPopover(
                                receivers: ownerDecidingReceivers,
                                listsNothing: false,
                                endedFailure: nil,
                                onDisconnect: {}
                            )
                            .environment(start),
                            bottom: 76,
                            trailing: 96,
                            arrowFromTrailing: 132,
                            over: window
                        )
                    )
                }
            },
            ShotScene(
                id: "mac.playback.cast-picker",
                size: CGSize(width: 1200, height: 760),
                frame: .window(title: "bae", titleBar: .hidden)
            ) {
                libraryWindowStage(castStore: receiversCastStore(), held: []) {
                    window in
                    AnyView(
                        OverWindow.popover(
                            MacCastPopover(
                                receivers: ownerDecidingReceivers,
                                listsNothing: false,
                                endedFailure: nil,
                                onDisconnect: {}
                            )
                            .environment(CastStart.stub()),
                            bottom: 76,
                            trailing: 96,
                            arrowFromTrailing: 132,
                            over: window
                        )
                    )
                }
            },
            ShotScene(
                id: "mac.playback.casting",
                size: CGSize(width: 1200, height: 760),
                frame: .window(title: "bae", titleBar: .hidden)
            ) {
                // A receiver fetches the track itself, so this Mac holds none.
                libraryWindowStage(castStore: receiversCastStore(), held: []) {
                    $0
                }
            },
            ShotScene(
                id: "mac.playback.casting.no-volume",
                size: CGSize(width: 1200, height: 760),
                frame: .window(title: "bae", titleBar: .hidden)
            ) {
                let uiStore = UiStore()
                let backing = boardLibraryBacking(uiStore: uiStore)
                let castStore = CastStore()
                // A receiver that takes no volume from bae, as a UPnP renderer
                // with no RenderingControl service is.
                castStore.applyStatus(
                    .on(
                        device: BridgeCastReceiver(
                            id: "living-room",
                            name: "Living Room",
                            kind: .dlna,
                            model: nil,
                            address: "192.168.1.41",
                            takesVolume: false
                        )
                    )
                )
                let images = coverGalleryImages()
                return ShotStage(
                    ShotScenes.libraryWindow(
                        uiStore: uiStore,
                        backing: backing,
                        // A receiver fetches the track itself, so this Mac holds none of it.
                        playbackStore: boardPlayback(held: []),
                        castStore: castStore,
                        images: images,
                        size: CGSize(width: 1200, height: 760)
                    ),
                    images: images
                ) {
                    (backing.session.albums.list?.positionCount ?? 0) > 0
                }
            },
            ShotScene(
                id: "mac.playback.cast-pin",
                size: CGSize(width: 1200, height: 760),
                frame: .window(title: "bae", titleBar: .hidden)
            ) {
                castPinSheet(asking: pinRequest(), typed: "48")
            },
            ShotScene(
                id: "mac.playback.cast-pin.pairing",
                size: CGSize(width: 1200, height: 760),
                frame: .window(title: "bae", titleBar: .hidden)
            ) {
                castPinSheet(asking: pinRequest(), typed: "4821", pairing: true)
            },
            ShotScene(
                id: "mac.playback.cast-pin.wrong-code",
                size: CGSize(width: 1200, height: 760),
                frame: .window(title: "bae", titleBar: .hidden)
            ) {
                castPinSheet(
                    asking: pinRequest(lastTry: .wrongCode),
                    typed: "4821"
                )
            },
            ShotScene(
                id: "mac.playback.cast-pin.password",
                size: CGSize(width: 1200, height: 760),
                frame: .window(title: "bae", titleBar: .hidden)
            ) {
                castPinSheet(
                    asking: BridgeAirPlayCodeRequest(
                        code: .password,
                        why: .firstPairing,
                        lastTry: nil
                    ),
                    typed: "gardenwall"
                )
            },
            ShotScene(
                id: "mac.playback.cast-pin.refused",
                size: CGSize(width: 1200, height: 760),
                frame: .window(title: "bae", titleBar: .hidden)
            ) {
                castAlert(
                    CastAlertContent.refused(
                        by: kitchen.name,
                        error: DisplayError(
                            line:
                                BridgeErrorCategory.airPlayLockedOut(
                                    receiver: kitchen.name
                                )
                                .localizedLine
                        )
                    )
                )
            },
            ShotScene(
                id: "mac.playback.cast-pin.pairing-lost",
                size: CGSize(width: 1200, height: 760),
                frame: .window(title: "bae", titleBar: .hidden)
            ) {
                castAlert(CastAlertContent.pairingLost(error: pairingLost) {})
            },
        ]
    }

    /// The AirPlay receiver the pairing boards cast to.
    private static let kitchen = BridgeCastReceiver(
        id: "5855CA1A2B3C",
        name: "Kitchen",
        kind: .airPlay,
        model: nil,
        address: "192.168.1.40",
        takesVolume: true
    )

    /// Living Room playing, then Kitchen and the Den's UPnP receiver, as the
    /// owner-deciding boards list them.
    private static let ownerDecidingReceivers = listedReceivers(
        casting: livingRoom,
        found: [
            kitchen,
            BridgeCastReceiver(
                id: "den",
                name: "Den receiver",
                kind: .dlna,
                model: nil,
                address: "192.168.1.57",
                takesVolume: true
            ),
        ]
    )

    /// The Chromecast the owner-deciding boards play on.
    private static let livingRoom = BridgeCastReceiver(
        id: "living-room",
        name: "Living Room",
        kind: .cast,
        model: nil,
        address: "192.168.1.42",
        takesVolume: true
    )

    /// A cast to Kitchen once Kitchen has held bae's request for five
    /// seconds.
    private static let kitchenOwnerDeciding = CastStart.Connecting(
        receiver: kitchen,
        ownerDeciding: true
    )

    /// Playback on Living Room, with the owner-deciding boards' receivers
    /// found.
    private static func receiversCastStore() -> CastStore {
        let castStore = CastStore()
        castStore.applyStatus(.on(device: livingRoom))
        castStore.receivers = ownerDecidingReceivers
        castStore.listsNothing = false
        return castStore
    }

    /// The playback error for Kitchen no longer accepting this device.
    private static var pairingLost: DisplayError {
        DisplayError(
            .audioOutput(problem: .airPlayPairingLost(receiver: kitchen))
        )
    }

    /// A first pairing with a receiver that shows a 4-digit PIN.
    private static func pinRequest(
        lastTry: BridgeAirPlayCodeRefused? = nil
    ) -> BridgeAirPlayCodeRequest {
        BridgeAirPlayCodeRequest(
            code: .pin,
            why: .firstPairing,
            lastTry: lastTry
        )
    }

    /// The pairing sheet asking `request` of Kitchen over the library
    /// window, its field holding `typed`, with Pairing… once `pairing`.
    private static func castPinSheet(
        asking request: BridgeAirPlayCodeRequest,
        typed: String,
        pairing: Bool = false
    ) -> ShotStage {
        let sheet = CastStart.CodeSheet.drawn(
            request,
            of: kitchen,
            pairing: pairing
        )
        let stage = libraryWindowStage { window in
            AnyView(
                OverWindow.attachedSheet(
                    MacPlaybackCastPin(
                        sheet: sheet,
                        typed: typed,
                        onPair: { _ in },
                        onCancel: {}
                    ),
                    over: window
                )
            )
        }
        // A field that is off or empty has no text for the caret to follow,
        // and a refused code is selected, so typing replaces it.
        return pairing || typed.isEmpty || request.lastTry != nil
            ? stage.awaitingSheet() : stage.awaitingTypedText()
    }

    /// A cast's failure alert over the library window.
    private static func castAlert(
        _ alert: (MacAlertWords, [MacAlertButton])
    ) -> ShotStage {
        libraryWindowStage { window in
            AnyView(OverWindow.alert(alert, over: window))
        }
        .awaitingAlert()
    }

    /// The library window with "Low Tide Hours" playing, where `castStore`
    /// says, with the parts of it this Mac holds (`held`: none while a
    /// receiver plays it, which fetches the track itself), `dressed` with
    /// what opens over it.
    private static func libraryWindowStage(
        castStore: CastStore = CastStore(),
        held: [BridgeTrackSpan] = [BridgeTrackSpan(start: 0, end: 0.6)],
        dressed: (AnyView) -> AnyView
    ) -> ShotStage {
        let uiStore = UiStore()
        let backing = boardLibraryBacking(uiStore: uiStore)
        let images = coverGalleryImages()
        let window = ShotScenes.libraryWindow(
            uiStore: uiStore,
            backing: backing,
            playbackStore: boardPlayback(held: held),
            castStore: castStore,
            images: images,
            size: CGSize(width: 1200, height: 760)
        )
        return ShotStage(dressed(AnyView(window)), images: images) {
            (backing.session.albums.list?.positionCount ?? 0) > 0
        }
    }
}
