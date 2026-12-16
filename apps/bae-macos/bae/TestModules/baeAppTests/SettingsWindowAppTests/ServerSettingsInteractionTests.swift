import AppKit
import ApplicationServices
import BaeKit
import FakeCore
import Testing

@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

@MainActor
@Suite("Server settings interactions")
struct ServerSettingsInteractionTests {
    @Test("Turning on Subsonic without sign-in details shows Offline")
    func enablingSubsonicWithoutCredentialsShowsOffline() async throws {
        try await SettingsInteractionWindow.open(.subsonic) { settings in
            let toggle = try settings.control(
                "Subsonic server",
                role: kAXCheckBoxRole
            )
            try await settings.interact(
                .toggleSettingsSubsonic,
                calls: [
                    RecordedCall("setSubsonicEnabled", "true")
                ]
            ) {
                try settings.click(toggle)
                try await settings.settled()
                settings.app.handle.fakeSettings.oweSubsonic(
                    BridgeSubsonicView(
                        status: .notRunning(
                            causes: [.missingUsername, .missingPassword],
                            tone: .warning
                        ),
                        networks: [],
                        passwordSaved: false
                    )
                )
            } check: {
                try settings.expectSwitch("Subsonic server", on: true)
                try settings.expectLabel(containing: "Not running")
                try settings.expectLabel(containing: "Offline")
            }
        }
    }

    @Test("Choosing Every network shows that choice in Available on")
    func choosingEveryNetworkShowsTheNewNetwork() async throws {
        try await SettingsInteractionWindow.open(.subsonic) { settings in
            try settings.expectChoice("This Mac only", in: "Available on")
            try await settings.choose(
                "Every network",
                in: "Available on",
                .changeSettingsSubsonicNetwork,
                calls: [RecordedCall("setSubsonicNetwork", "every")]
            )
        }
    }

    @Test("Turning off the MCP server removes its URL")
    func disablingMcpRemovesItsAddress() async throws {
        var config = BridgeConfig.fake()
        config.mcp.enabled = true
        try await SettingsInteractionWindow.open(.automation, config: config) {
            settings in
            let toggle = try settings.control(
                "Enable MCP server",
                role: kAXCheckBoxRole
            )
            try settings.expectText("http://127.0.0.1:47777/mcp")
            try await withMcpAnswersHeld(in: settings) {
                try await settings.interact(
                    .toggleSettingsMcp,
                    calls: [
                        RecordedCall("setMcpServerConfig", "false, 47777"),
                        RecordedCall("getMcpServerStatus"),
                    ]
                ) {
                    try settings.click(toggle)
                    try await finishMcpSave(
                        enabled: false,
                        port: 47777,
                        in: settings
                    )
                } check: {
                    try settings.expectSwitch("Enable MCP server", on: false)
                    try settings.expectText("Disabled")
                }
            }
        }
    }

    @Test("Submitting a Subsonic port shows the stored port")
    func submittingSubsonicPortShowsTheNewPort() async throws {
        try await SettingsInteractionWindow.open(.subsonic) { settings in
            try await settings.submit(
                "4540",
                field: "Port",
                interaction: .changeSettingsSubsonicPort,
                calls: [RecordedCall("setSubsonicPort", "4540")]
            ) { () throws in
                try expectValue("4540", field: "Port", in: settings)
            }
        }
    }

    @Test("Submitting a Subsonic username shows the stored username")
    func submittingUsernameShowsTheNewName() async throws {
        try await SettingsInteractionWindow.open(.subsonic) { settings in
            try await settings.submit(
                "listener",
                field: "Username",
                interaction: .changeSettingsSubsonicName,
                calls: [RecordedCall("setSubsonicUsername", "listener")]
            ) { () throws in
                try expectValue("listener", field: "Username", in: settings)
            }
        }
    }

    @Test("Submitting a Subsonic password shows the saved-password placeholder")
    func submittingPasswordShowsTheSavedMarker() async throws {
        try await SettingsInteractionWindow.open(.subsonic) { settings in
            try await settings.submit(
                "fixture-password",
                field: "Password",
                interaction: .changeSettingsSubsonicPassword,
                calls: [RecordedCall("setSubsonicPassword", "fixture-password")]
            ) { () throws in
                let field = try settings.control(
                    "Password",
                    role: kAXTextFieldRole
                )
                #expect(field.placeholder == "••••••••")
            }
        }
    }

    @Test("Submitting a new MCP port shows the server URL at that port")
    func submittingMcpPortShowsTheNewAddress() async throws {
        var config = BridgeConfig.fake()
        config.mcp.enabled = true
        try await SettingsInteractionWindow.open(.automation, config: config) {
            settings in
            let port = try settings.control("Port", role: kAXTextFieldRole)
            try settings.type("47778", into: port)
            try await withMcpAnswersHeld(in: settings) {
                try await settings.interact(
                    .changeSettingsMcpPort,
                    calls: [
                        RecordedCall("setMcpServerConfig", "true, 47778"),
                        RecordedCall("getMcpServerStatus"),
                    ]
                ) {
                    try HostedInput.keyDown(.return, in: settings.window)
                    try await finishMcpSave(
                        enabled: true,
                        port: 47778,
                        in: settings
                    )
                } check: {
                    try settings.expectText("http://127.0.0.1:47778/mcp")
                }
            }
        }
    }
}

extension ServerSettingsInteractionTests {
    private func withMcpAnswersHeld(
        in settings: SettingsInteractionWindow,
        _ body: () async throws -> Void
    ) async throws {
        let line = settings.app.line
        line.hold(call: "setMcpServerConfig")
        line.hold(call: "getMcpServerStatus")
        defer {
            line.handOnHeld(call: "setMcpServerConfig")
            line.handOnHeld(call: "getMcpServerStatus")
        }
        try await body()
    }

    private func finishMcpSave(
        enabled: Bool,
        port: UInt16,
        in settings: SettingsInteractionWindow
    ) async throws {
        let line = settings.app.line
        try await Wait.untilSettled(
            "the MCP preferences write",
            window: settings.window,
            fake: line
        ) {
            line.calls.all.contains(
                RecordedCall("setMcpServerConfig", "\(enabled), \(port)")
            )
        }

        // The store has committed the write and delivered its preferences.
        // The call's return and the server's status arrive on later turns.
        settings.app.handle.fakeSettings.oweMcpConfiguration(
            BridgeMcpConfig(enabled: enabled, port: port)
        )
        try await Wait.untilSettled(
            "the updated MCP status request",
            window: settings.window,
            fake: line
        ) {
            line.calls.all.filter { $0.name == "getMcpServerStatus" }.count == 2
        }
        try #require(line.handOnHeld(call: "setMcpServerConfig"))
        try await settings.settled()
        try #require(line.handOnHeld(call: "getMcpServerStatus"))
    }

    @Test("Copy beside the Subsonic address copies the address shown")
    func copyingTheAddressUsesTheVisibleUrl() async throws {
        var config = BridgeConfig.fake()
        config.subsonic.enabled = true
        config.subsonic.username = "listener"
        let address = "http://localhost:4533"
        var copied: [String] = []
        try await SettingsInteractionWindow.open(
            .subsonic,
            config: config,
            copySubsonicAddress: {
                copied.append($0)
            },
            prepare: { app in
                app.handle.fakeSettings.subsonicState.change {
                    $0 = BridgeSubsonicView(
                        status: .running(addresses: [
                            BridgeServedAddress(url: address, interface: nil)
                        ]),
                        networks: [],
                        passwordSaved: true
                    )
                }
            },
            body: { settings in
                try settings.expectText(address)
                let button = try settings.control("Copy", role: kAXButtonRole)
                try await settings.interact(.copySettingsSubsonicAddress) {
                    try settings.click(button)
                } check: {
                    #expect(copied == [address])
                }
            }
        )
    }

    @Test("A refused MCP save restores the disabled switch and shows the error")
    func refusedMcpToggleRestoresTheStoredValue() async throws {
        try await SettingsInteractionWindow.open(
            .automation,
            prepare: { app in
                app.handle.fakeSettings.mcpWriteError.change {
                    $0 = .Diagnostic(
                        category: .config,
                        detail: "Test configuration refusal"
                    )
                }
            },
            body: { settings in
                let toggle = try settings.control(
                    "Enable MCP server",
                    role: kAXCheckBoxRole
                )
                try await settings.interact(
                    .refuseSettingsMcp,
                    calls: [RecordedCall("setMcpServerConfig", "true, 47777")]
                ) {
                    try settings.click(toggle)
                } check: {
                    try settings.expectSwitch("Enable MCP server", on: false)
                    try settings.expectLabel(
                        containing: "Could not update MCP settings"
                    )
                }
            }
        )
    }

    private func expectValue(
        _ text: String,
        field name: String,
        in settings: SettingsInteractionWindow
    ) throws {
        let field = try settings.control(name, role: kAXTextFieldRole)
        guard case .text(let actual) = field.value else {
            Issue.record("The \(name) field has no value")
            return
        }
        #expect(actual == text)
    }
}

extension SettingsInteractionWindow {
    fileprivate func submit(
        _ text: String,
        field name: String,
        interaction: Interaction,
        calls: [RecordedCall],
        check: () throws -> Void
    ) async throws {
        let field = try control(name, role: kAXTextFieldRole)
        try type(text, into: field)
        try await settled()
        try await interact(interaction, calls: calls) {
            try HostedInput.keyDown(.return, in: window)
        } check: {
            try check()
        }
    }
}
