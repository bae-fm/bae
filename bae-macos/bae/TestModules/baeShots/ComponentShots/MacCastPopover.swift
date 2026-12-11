import BaeKit
import BaeKitServices
import BaeKitViews
import SwiftUI

@testable import NowPlaying
@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    /// `MacCastPopover`: over a receiver cast to, with long names, with
    /// nothing cast to, while a cast connects, while the receiver's owner
    /// decides, and with no receivers.
    public static let macCastPopoverScenes: [ShotScene] = [
        castPopover(
            "mac.component.cast-popover.casting",
            casting: castReceiver("Living Room", .cast),
            found: [
                castReceiver("Kitchen", .airPlay),
                castReceiver("Den receiver", .dlna),
            ]
        ),
        castPopover(
            "mac.component.cast-popover.long-names",
            casting: castReceiver("Upstairs Living Room Soundbar", .cast),
            found: [
                castReceiver("Kitchen", .airPlay),
                castReceiver(
                    "Home theater receiver in the basement",
                    .dlna
                ),
            ]
        ),
        castPopover(
            "mac.component.cast-popover.not-casting",
            found: [
                castReceiver("Living Room", .cast),
                castReceiver("Kitchen", .airPlay),
            ]
        ),
        castPopover(
            "mac.component.cast-popover.connecting",
            found: [
                castReceiver("Living Room", .cast),
                castReceiver("Kitchen", .airPlay),
            ],
            connecting: CastStart.Connecting(
                receiver: castReceiver("Kitchen", .airPlay),
                ownerDeciding: false
            )
        ),
        castPopover(
            "mac.component.cast-popover.owner-deciding",
            found: [
                castReceiver("Living Room", .cast),
                castReceiver("Kitchen", .airPlay),
            ],
            connecting: CastStart.Connecting(
                receiver: castReceiver("Kitchen", .airPlay),
                ownerDeciding: true
            )
        ),
        castPopover("mac.component.cast-popover.no-receivers"),
    ]

    /// The rows the picker lists: `casting` first when there is one, then
    /// `found`.
    public static func listedReceivers(
        casting: BridgeCastReceiver?,
        found: [BridgeCastReceiver]
    ) -> [BridgeListedCastReceiver] {
        (casting.map {
            [BridgeListedCastReceiver(receiver: $0, isCasting: true)]
        } ?? [])
            + found.map {
                BridgeListedCastReceiver(receiver: $0, isCasting: false)
            }
    }

    private static func castPopover(
        _ id: String,
        casting: BridgeCastReceiver? = nil,
        found: [BridgeCastReceiver] = [],
        connecting: CastStart.Connecting? = nil
    ) -> ShotScene {
        component(id, width: wideColumn, height: 260) {
            // The board draws the popover's face with its arrow at the
            // middle of the lower edge, as the app's popover panel does.
            // Its body ends 10 points above the cell's bottom, flush with
            // the cell's end, which reaches 32 points past the wide column.
            MacPopoverInPlace(arrowSide: .bottom, arrowOffset: 130) {
                MacCastPopover(
                    receivers: listedReceivers(casting: casting, found: found),
                    listsNothing: casting == nil && found.isEmpty,
                    endedFailure: nil,
                    onDisconnect: {}
                )
                // The board's popover is 260 points wide, which the names
                // wrap within.
                .frame(width: 260)
                .fixedSize(horizontal: false, vertical: true)
            }
            .padding(
                .bottom,
                10 - MacPopoverMetrics.arrowLength
                    - MacPopoverMetrics.shadowRoom
            )
            .padding(.trailing, -MacPopoverMetrics.shadowRoom)
            .frame(
                width: wideColumn + 32,
                height: 260,
                alignment: .bottomTrailing
            )
            .environment(
                connecting.map { CastStart.drawn(connecting: $0) }
                    ?? CastStart.stub()
            )
        }
    }
}
