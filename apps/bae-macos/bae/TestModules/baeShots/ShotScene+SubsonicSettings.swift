import BaeKit
import BaeKitViews
import SwiftUI

@testable import MacServices
@testable import SettingsWindow
@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    /// The Settings window on the Subsonic pane, one scene for each of the
    /// `mac.settings.subsonic.*` boards: the server off, running on one
    /// network and on every network, each reason it isn't running that a
    /// board draws, and the Available on menu open.
    static let subsonicSettingsScenes: [ShotScene] = [
        ShotScene(
            id: "mac.settings.subsonic.off",
            size: CGSize(width: 690, height: 600),
            frame: .window(title: "Settings", titleBar: .hidden)
        ) {
            subsonicStage(
                SubsonicShot(
                    status: .off,
                    network: .thisMachine,
                    enabled: false,
                    username: "",
                    passwordSaved: false
                )
            )
        },
        ShotScene(
            id: "mac.settings.subsonic.running",
            size: CGSize(width: 690, height: 600),
            frame: .window(title: "Settings", titleBar: .hidden)
        ) {
            subsonicStage(
                SubsonicShot(status: .running(addresses: [onWifi]))
            )
        },
        ShotScene(
            id: "mac.settings.subsonic.every-network",
            size: CGSize(width: 690, height: 600),
            frame: .window(title: "Settings", titleBar: .hidden)
        ) {
            subsonicStage(
                SubsonicShot(
                    status: .running(addresses: [onWifi, onTailscale]),
                    network: .every
                )
            )
        },
        ShotScene(
            id: "mac.settings.subsonic.no-sign-in",
            size: CGSize(width: 690, height: 600),
            frame: .window(title: "Settings", titleBar: .hidden)
        ) {
            subsonicStage(
                SubsonicShot(
                    status: .notRunning(
                        causes: [.missingUsername, .missingPassword],
                        tone: .warning
                    ),
                    username: "",
                    passwordSaved: false
                )
            )
        },
        ShotScene(
            id: "mac.settings.subsonic.port-taken",
            size: CGSize(width: 690, height: 600),
            frame: .window(title: "Settings", titleBar: .hidden)
        ) {
            subsonicStage(
                SubsonicShot(
                    status: .notRunning(causes: [.portTaken], tone: .warning)
                )
            )
        },
        ShotScene(
            id: "mac.settings.subsonic.start-failed",
            size: CGSize(width: 690, height: 600),
            frame: .window(title: "Settings", titleBar: .hidden)
        ) {
            subsonicStage(
                SubsonicShot(
                    status: .notRunning(
                        causes: [
                            .failed(detail: "Can't assign requested address")
                        ],
                        tone: .danger
                    )
                )
            )
        },
        ShotScene(
            id: "mac.settings.subsonic.network-menu",
            size: CGSize(width: 690, height: 600),
            frame: .window(title: "Settings", titleBar: .hidden)
        ) {
            subsonicStage(
                SubsonicShot(status: .running(addresses: [onWifi])),
                // Lower than in network-gone: the address under Available
                // on makes its row taller.
                menuTop: 83
            )
        },
        ShotScene(
            id: "mac.settings.subsonic.network-gone",
            size: CGSize(width: 690, height: 600),
            frame: .window(title: "Settings", titleBar: .hidden)
        ) {
            subsonicStage(
                SubsonicShot(
                    status: .notRunning(
                        causes: [.networkGone(interface: "en0")],
                        tone: .warning
                    ),
                    wifiAddress: nil
                ),
                menuTop: 77
            )
        },
    ]

    private static let onWifi = BridgeServedAddress(
        url: "http://192.168.1.20:4533",
        interface: "en0"
    )

    private static let onTailscale = BridgeServedAddress(
        url: "http://100.64.0.3:4533",
        interface: "utun4"
    )

    /// The Settings window on the Subsonic pane showing `shot`. With
    /// `menuTop`, the Available on menu is drawn open over its pop-up, that
    /// far below the window's top.
    private static func subsonicStage(
        _ shot: SubsonicShot,
        menuTop: CGFloat? = nil
    ) -> ShotStage {
        let content = shot.content
        let window = SettingsWindowShot(
            tab: .subsonic,
            subsonic: SubsonicStore(view: content.view),
            page: content
        )
        guard let menuTop else { return ShotStage(window) }
        let menu = MacMenu(
            content.networkOptions,
            selection: content.config.network,
            select: { _ in }
        )
        return ShotStage(
            ZStack(alignment: .topTrailing) {
                window
                MacMenuInPlace(
                    { menu.entries },
                    highlighted: menu.chosen,
                    kind: .popUp
                )
                // The chosen line is on the pop-up's, and the menu is moved
                // in to stay inside the window.
                .padding(.top, menuTop)
                .padding(.trailing, 26)
            }
        )
    }
}

/// What a Subsonic board shows: the server on Wi-Fi with its sign-in saved,
/// except where the board says otherwise.
private struct SubsonicShot {
    let status: BridgeSubsonicStatus
    var network = BridgeSubsonicNetwork.interface(interface: "en0")
    var enabled = true
    var username = "mara"
    var passwordSaved = true
    /// Wi-Fi's address; none while it is not connected.
    var wifiAddress: String? = "192.168.1.20"

    @MainActor
    var content: SubsonicSettingsContent {
        SubsonicSettingsContent(
            subsonic: SubsonicServer(
                setEnabled: { _ in },
                setPort: { _ in },
                setUsername: { _ in },
                setNetwork: { _ in },
                setPassword: { _ in }
            ),
            view: BridgeSubsonicView(
                status: status,
                networks: [
                    BridgeNetworkChoice(
                        interface: "en0",
                        address: wifiAddress
                    ),
                    BridgeNetworkChoice(
                        interface: "utun4",
                        address: "100.64.0.3"
                    ),
                ],
                passwordSaved: passwordSaved
            ),
            config: BridgeSubsonicConfig(
                enabled: enabled,
                port: 4533,
                username: username,
                network: network
            ),
            names: NetworkNames(
                byInterface: ["en0": "Wi-Fi", "utun4": "Tailscale"]
            ),
            copy: { _ in },
            showError: { _ in }
        )
    }
}
