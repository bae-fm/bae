import AppKit
import BaeKit
import BaeKitServices
import BaeKitViews
import SwiftUI

@testable import Fixtures
@testable import MacComponents
@testable import MacServices
@testable import SettingsWindow
@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    /// The Sync page of a library that a computer keeps
    /// (`mac.settings.sync.kept-here*` and `mac.settings.sync.kept-on*`): on
    /// the Mac that keeps it, how devices connect and what stops them, and on
    /// another Mac, whether the computer answers.
    static let keptLibrarySettingsScenes: [ShotScene] =
        keptHereScenes + keptOnScenes

    private static let keptHereScenes: [ShotScene] = [
        ShotScene(
            id: "mac.settings.sync.kept-here",
            size: CGSize(width: 690, height: 660),
            frame: .window(title: "Settings", titleBar: .hidden)
        ) {
            keptHerePage(
                .running([.wifi, .tailscale])
            )
        },
        ShotScene(
            id: "mac.settings.sync.kept-here-no-address",
            size: pageSize,
            frame: .window(title: "Settings", titleBar: .hidden)
        ) {
            keptHerePage(.running([.wifi]), external: nil)
        },
        ShotScene(
            id: "mac.settings.sync.kept-here-bad-address",
            size: pageSize,
            frame: .window(title: "Settings", titleBar: .hidden)
        ) {
            let address = TypedAddress("my house")
            return keptHerePage(
                .running([.wifi]),
                external: nil,
                isDrawn: address.isRefused(in:)
            )
        },
        ShotScene(
            id: "mac.settings.sync.kept-here-port-taken",
            size: pageSize,
            frame: .window(title: "Settings", titleBar: .hidden)
        ) {
            keptHerePage(.notRunning(reason: .portTaken))
        },
        ShotScene(
            id: "mac.settings.sync.kept-here-network-gone",
            size: pageSize,
            frame: .window(title: "Settings", titleBar: .hidden)
        ) {
            keptHerePage(
                .notRunning(reason: .networkGone(interface: "en0")),
                network: .interface(interface: "en0"),
                wifiAddress: nil,
                menuTop: 126
            )
        },
        ShotScene(
            id: "mac.settings.sync.kept-here-failed",
            size: pageSize,
            frame: .window(title: "Settings", titleBar: .hidden)
        ) {
            keptHerePage(
                .notRunning(
                    reason: .failed(detail: "Too many open files (os error 24)")
                )
            )
        },
        ShotScene(
            id: "mac.settings.sync.kept-here-not-announced",
            size: pageSize,
            frame: .window(title: "Settings", titleBar: .hidden)
        ) {
            keptHerePage(
                .running([.wifi]),
                discovery: .failed(detail: "the service could not register")
            )
        },
        ShotScene(
            id: "mac.settings.sync.kept-here-local-network-off",
            size: pageSize,
            frame: .window(title: "Settings", titleBar: .hidden)
        ) {
            keptHerePage(.running([.wifi]), discovery: .notAllowed)
        },
    ]

    private static let keptOnScenes: [ShotScene] = [
        ShotScene(
            id: "mac.settings.sync.kept-on",
            size: pageSize,
            frame: .window(title: "Settings", titleBar: .hidden)
        ) {
            keptOnPage(route: .localNetwork, shown: .fixtureSynced)
        },
        ShotScene(
            id: "mac.settings.sync.kept-on-no-answer",
            size: pageSize,
            frame: .window(title: "Settings", titleBar: .hidden)
        ) {
            keptOnPage(route: nil, shown: noAnswer)
        },
        ShotScene(
            id: "mac.settings.sync.kept-on-local-network-off",
            size: pageSize,
            frame: .window(title: "Settings", titleBar: .hidden)
        ) {
            keptOnPage(route: nil, shown: localNetworkOff)
        },
    ]

    private static let pageSize = CGSize(width: 690, height: 600)

    /// The computer that keeps the boards' library on another Mac.
    private static let computer = "Ana’s Mac"

    /// The Sync page on the Mac that keeps the library. With `menuTop`, the
    /// Available on menu is drawn open over its pop-up, that far below the
    /// window's top.
    @MainActor
    private static func keptHerePage(
        _ serving: BridgeServing,
        discovery: BridgeDiscovery = .announced,
        network: BridgeServedNetwork = .every,
        external: String? = "music.example.com",
        wifiAddress: String? = "192.168.1.20",
        menuTop: CGFloat? = nil,
        isDrawn: (@MainActor (NSView) -> Bool)? = nil
    ) -> ShotStage {
        let kept = BridgeKeptHere.board(
            serving,
            discovery: discovery,
            network: network,
            external: external,
            wifiAddress: wifiAddress
        )
        let shown: BridgeSyncShown =
            switch serving {
            case .running: .fixtureSynced
            case .notRunning: .notReachable
            }
        let window = keptLibraryWindow(
            at: .ownComputer(computer: nil),
            shown: shown,
            kept: .keptHere(kept)
        )
        if let menuTop {
            let menu = MacMenu(
                MacKeptHere(kept: kept, keeping: LibraryKeeping())
                    .networkOptions(names: .board),
                selection: network,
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
                    // The chosen line is on the pop-up's, and the menu is
                    // moved in to stay inside the window.
                    .padding(.top, menuTop)
                    .padding(.trailing, 26)
                }
            )
        }
        guard let isDrawn else { return ShotStage(window) }
        return ShotStage(window, isDrawn: isDrawn)
    }

    /// The Sync page of the library on another Mac.
    @MainActor
    private static func keptOnPage(
        route: BridgeComputerRoute?,
        shown: BridgeSyncShown
    ) -> ShotStage {
        ShotStage(
            keptLibraryWindow(
                at: .ownComputer(computer: computer),
                shown: shown,
                kept: KeptLibraryStaging(
                    cloudHome: .keptOn(computer: computer, route: route)
                )
            )
        )
    }

    /// The Settings window on the Sync page of a library stored at `storage`,
    /// which `kept` says how a computer keeps.
    @MainActor
    static func keptLibraryWindow(
        at storage: BridgeStorageLocation,
        shown: BridgeSyncShown,
        kept: KeptLibraryStaging
    ) -> some View {
        SettingsWindowShot(
            shown: shown,
            keptHere: storage == .ownComputer(computer: nil),
            page: macSettingsSyncPreview(
                MacSettingsLibraryPreviewFixture(storage: storage),
                shown: shown,
                kept: kept
            )
        )
    }

    /// Ana's Mac has not answered for two hours.
    static let noAnswer = BridgeSyncShown(
        status: aboutComputer("core.sync.status.waiting_for_computer"),
        shortStatus: aboutComputer("core.sync.status.waiting_for_computer"),
        tone: .neutral,
        cause: .computerNotReached(
            computer: computer,
            since: Calendar.current.date(
                bySettingHour: 14,
                minute: 14,
                second: 0,
                of: ShotClock.now
            ),
            unsentChanges: false
        ),
        fix: .retryNow,
        lastSynced: ShotClock.moment(secondsAgo: 2 * 3_600)
    )

    /// The system refuses bae the local network, two hours after the last
    /// sync.
    private static let localNetworkOff = BridgeSyncShown(
        status: BridgeMessage(
            key: "core.sync.status.local_network_off",
            args: []
        ),
        shortStatus: BridgeMessage(
            key: "core.sync.status.local_network_off",
            args: []
        ),
        tone: .warning,
        cause: .localNetworkOff(computer: computer),
        fix: .turnOnLocalNetwork,
        lastSynced: ShotClock.moment(secondsAgo: 2 * 3_600)
    )

    private static func aboutComputer(_ key: String) -> BridgeMessage {
        BridgeMessage(
            key: key,
            args: [BridgeMessageArg(name: "computer", value: computer)]
        )
    }
}

extension KeptLibraryStaging {
    /// The library on the Mac that keeps it, as `kept` says. The address field
    /// takes no text as an address.
    static func keptHere(_ kept: BridgeKeptHere) -> KeptLibraryStaging {
        KeptLibraryStaging(
            cloudHome: .keptHere,
            library: .here(kept: kept),
            keeping: LibraryKeeping(setExternalAddress: { _ in .notAnAddress }),
            names: .board
        )
    }
}

extension BridgeKeptHere {
    /// The boards' library on the Mac that keeps it, which has Wi-Fi and a
    /// VPN.
    static func board(
        _ serving: BridgeServing,
        discovery: BridgeDiscovery = .announced,
        network: BridgeServedNetwork = .every,
        external: String? = "music.example.com",
        wifiAddress: String? = "192.168.1.20"
    ) -> BridgeKeptHere {
        BridgeKeptHere(
            network: network,
            port: 4610,
            external: external,
            networks: [
                BridgeNetworkChoice(interface: "en0", address: wifiAddress),
                BridgeNetworkChoice(interface: "utun4", address: "100.64.0.3"),
            ],
            serving: serving,
            discovery: discovery
        )
    }
}

extension BridgeServing {
    fileprivate static func running(
        _ addresses: [BridgeConnectAddress]
    ) -> BridgeServing {
        .running(addresses: addresses, firewall: nil)
    }
}

extension BridgeConnectAddress {
    static let wifi = BridgeConnectAddress(
        address: "192.168.1.20:4610",
        interface: "en0"
    )
    static let tailscale = BridgeConnectAddress(
        address: "100.64.0.3:4610",
        interface: "utun4"
    )
}

extension NetworkNames {
    /// The names of the boards' networks.
    fileprivate static let board = NetworkNames(
        byInterface: ["en0": "Wi-Fi", "utun4": "Tailscale"]
    )
}

extension BridgeSyncShown {
    /// No device can connect to this Mac, which keeps the library.
    fileprivate static let notReachable = BridgeSyncShown(
        status: BridgeMessage(key: "core.sync.status.not_reachable", args: []),
        shortStatus: BridgeMessage(
            key: "core.sync.status.not_reachable",
            args: []
        ),
        tone: .warning,
        cause: .notReachable,
        fix: nil,
        lastSynced: nil
    )
}

/// An address a shot types into the External address field and leaves.
@MainActor
private final class TypedAddress {
    private let address: String
    private var typed = false

    init(_ address: String) {
        self.address = address
    }

    /// Takes the next step on the page of `host`, as a person would: types the
    /// address into its field, then leaves the field. True once the row says
    /// that it is no address.
    func isRefused(in host: NSView) -> Bool {
        guard let window = host.window else { return false }
        if typed {
            // Leaving the field sends the address, once SwiftUI has heard that
            // the field had the keyboard.
            window.makeFirstResponder(nil)
            return ShotScene.elementLabels(in: host, size: host.bounds.size)
                .contains { $0.hasPrefix("Enter an address such as") }
        }
        guard
            let field = SearchFocus.textFields(in: host)
                .first(where: {
                    $0.accessibilityLabel() == "External address"
                }),
            window.makeFirstResponder(field),
            let editor = field.currentEditor() as? NSTextView
        else { return false }
        editor.insertText(
            address,
            replacementRange: NSRange(
                location: 0,
                length: editor.string.utf16.count
            )
        )
        typed = true
        return false
    }
}
