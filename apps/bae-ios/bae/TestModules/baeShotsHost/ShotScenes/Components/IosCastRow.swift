import BaeKit
import SwiftUI

@testable import IosComponents
@testable import ShotScenes
@testable import ShotsHarness

extension ShotScene {
    /// `IosCastRow` alone in an `IosList`: each kind of receiver, the one
    /// playing, the list's wait, a receiver whose owner decides, the row's
    /// More menu, closed and open, the
    /// menu open upward from a row at the foot, and a name too long for its line.
    static let iosCastRowScenes: [ShotScene] = [
        castRow("ios.component.cast-row.airplay", kind: .airPlay),
        castRow("ios.component.cast-row.cast", kind: .cast),
        castRow("ios.component.cast-row.upnp", kind: .dlna),
        castRow("ios.component.cast-row.playing", kind: .airPlay, active: true),
        component("ios.component.cast-row.looking") {
            IosList {
                IosCastRow(.looking(Text("Looking for receivers…")), end: picker)
            }
        },
        castRow(
            "ios.component.cast-row.owner-deciding",
            kind: .airPlay,
            waiting: Text("Accept on \("Kitchen")…")
        ),
        castRow("ios.component.cast-row.menu", kind: .airPlay, end: menu),
        castRow(
            "ios.component.cast-row.menu-open",
            kind: .airPlay,
            end: menu,
            touches: "Options for Kitchen"
        ),
        castRow(
            "ios.component.cast-row.menu-open-playing",
            kind: .airPlay,
            active: true,
            end: menu,
            touches: "Options for Kitchen"
        ),
        ShotScene(
            id: "ios.component.cast-row.menu-open-upward",
            frame: .component,
            touches: "Options for Kitchen"
        ) {
            ShotStage(
                VStack(spacing: 0) {
                    Spacer(minLength: 0)
                    IosList {
                        IosCastRow(
                            .receiver(name: "Kitchen", kind: .airPlay, active: false, waiting: nil),
                            end: menu
                        )
                    }
                }
            )
        },
        castRow(
            "ios.component.cast-row.long-name",
            name: "Kitchen receiver on the shelf beside the window over the sink",
            kind: .airPlay
        ),
    ]

    private static var picker: IosCastRowEnd {
        .picker(onPlay: {}, onDisconnect: {})
    }

    private static var menu: IosCastRowEnd {
        .menu(onPlay: {}, onDetails: {}, onDisconnect: {})
    }

    private static func castRow(
        _ id: String,
        name: String = "Kitchen",
        kind: BridgeRendererKind,
        active: Bool = false,
        waiting: Text? = nil,
        end: IosCastRowEnd = picker,
        touches: ShotTouches = []
    ) -> ShotScene {
        ShotScene(id: id, frame: .component, touches: touches) {
            ShotStage(
                IosList {
                    IosCastRow(
                        .receiver(name: name, kind: kind, active: active, waiting: waiting),
                        end: end
                    )
                }
            )
        }
    }
}
