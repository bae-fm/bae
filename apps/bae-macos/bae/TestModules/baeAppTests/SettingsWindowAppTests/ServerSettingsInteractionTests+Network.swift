import ApplicationServices
import BaeKit
import FakeCore
import Testing

@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeSettingsTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

extension ServerSettingsInteractionTests {
    @Test("A network with no name of its own shows its interface's name")
    func aNetworkWithNoNameShowsItsInterface() async throws {
        var config = BridgeConfig.fake()
        config.subsonic.network = .interface(interface: "enp3s0")
        try await SettingsInteractionWindow.open(
            .subsonic,
            config: config,
            prepare: { app in
                app.handle.fakeSettings.subsonicState.change {
                    $0 = BridgeSubsonicView(
                        status: .off,
                        networks: [
                            BridgeNetworkChoice(
                                interface: "enp3s0",
                                address: "192.0.2.25"
                            )
                        ],
                        passwordSaved: false
                    )
                }
            },
            body: { settings in
                try await settings.withKeyFocus {
                    try settings.expectChoice("enp3s0", in: "Available on")
                    try await settings.openNetworkMenu(
                        listing: ["enp3s0 · 192.0.2.25"]
                    )
                }
            }
        )
    }

    @Test("A chosen network that is not connected says so in the pane and menu")
    func aDisconnectedNetworkSaysSoInTheMenu() async throws {
        var config = BridgeConfig.fake()
        config.subsonic.enabled = true
        config.subsonic.network = .interface(interface: "wlan0")
        try await SettingsInteractionWindow.open(
            .subsonic,
            config: config,
            prepare: { app in
                app.handle.fakeSettings.subsonicState.change {
                    $0 = BridgeSubsonicView(
                        status: .notRunning(
                            causes: [.networkGone(interface: "wlan0")],
                            tone: .warning
                        ),
                        networks: [
                            BridgeNetworkChoice(
                                interface: "wlan0",
                                address: nil
                            ),
                            BridgeNetworkChoice(
                                interface: "tailscale0",
                                address: "100.64.0.3"
                            ),
                        ],
                        passwordSaved: false
                    )
                }
            },
            body: { settings in
                try await settings.withKeyFocus {
                    try settings.expectText(
                        "Not running: wlan0 is not connected"
                    )
                    try await settings.openNetworkMenu(
                        listing: [
                            "wlan0 · not connected",
                            "tailscale0 · 100.64.0.3",
                        ]
                    )
                }
            }
        )
    }
}

extension SettingsInteractionWindow {
    /// Opens the Available on menu, checks that it lists `lines`, and closes
    /// it.
    fileprivate func openNetworkMenu(listing lines: [String]) async throws {
        let popUp = try control("Available on", role: kAXPopUpButtonRole)
        try await interact(.settings(.openSettingsSubsonicNetworkMenu)) {
            try click(popUp)
            try await settled("the menu to open") { OpenMenu.lines() != nil }
        } check: {
            let listed = OpenMenu.titles()
            #expect(lines.allSatisfy(listed.contains), "\(listed)")
        }
        try screen.key(.escape)
        try await settled("the menu to close") { OpenMenu.lines() == nil }
    }
}
