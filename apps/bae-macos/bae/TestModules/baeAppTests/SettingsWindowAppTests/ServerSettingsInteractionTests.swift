import AppKit
import ApplicationServices
import BaeKit
import BaeKitViews
import FakeCore
import Testing

@testable import MacComponents
@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeSettingsTestSupport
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
                .settings(.toggleSettingsSubsonic),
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
                let username = try settings.control(
                    "Username",
                    role: kAXTextFieldRole
                )
                let password = try settings.control(
                    "Password",
                    role: kAXTextFieldRole
                )
                // The rows' titles name the fields, which stay blank.
                #expect(username.placeholder == nil)
                #expect(password.placeholder == nil)
                let notes = try settings.nodes()
                    .filter {
                        $0.textWords == "Required to start the server"
                    }
                    .sorted { $0.y < $1.y }
                try #require(notes.count == 2)
                #expect(
                    abs(notes[0].y - username.y) < username.height
                        + notes[0].height
                )
                #expect(
                    abs(notes[1].y - password.y) < password.height
                        + notes[1].height
                )
            }
        }
    }

    @Test("Choosing Every network shows that choice in Available on")
    func choosingEveryNetworkShowsTheNewNetwork() async throws {
        try await SettingsInteractionWindow.open(.subsonic) { settings in
            try await settings.withKeyFocus {
                try settings.expectChoice("This Mac only", in: "Available on")
                try await settings.choose(
                    "Every network",
                    in: "Available on",
                    .settings(.changeSettingsSubsonicNetwork),
                    calls: [RecordedCall("setSubsonicNetwork", "every")]
                )
            }
        }
    }

    @Test("Submitting a Subsonic port shows the stored port")
    func submittingSubsonicPortShowsTheNewPort() async throws {
        try await SettingsInteractionWindow.open(.subsonic) { settings in
            try await settings.withKeyFocus {
                try await settings.submit(
                    "4540",
                    field: "Port",
                    interaction: .settings(.changeSettingsSubsonicPort),
                    calls: [RecordedCall("setSubsonicPort", "4540")]
                ) { () throws in
                    try expectValue("4540", field: "Port", in: settings)
                }
            }
        }
    }

    @Test("Submitting a Subsonic username shows the stored username")
    func submittingUsernameShowsTheNewName() async throws {
        try await SettingsInteractionWindow.open(.subsonic) { settings in
            try await settings.submit(
                "listener",
                field: "Username",
                interaction: .settings(.changeSettingsSubsonicName),
                calls: [RecordedCall("setSubsonicUsername", "listener")]
            ) { () throws in
                try expectValue("listener", field: "Username", in: settings)
            }
        }
    }

    @Test("Submitting a Subsonic password shows the saved-password placeholder")
    func submittingPasswordShowsTheSavedMarker() async throws {
        var config = BridgeConfig.fake()
        config.subsonic.username = "listener"
        let network = BridgeNetworkChoice(
            interface: "en0",
            address: "192.0.2.25"
        )
        try await SettingsInteractionWindow.open(
            .subsonic,
            config: config,
            prepare: { app in
                app.handle.fakeSettings.subsonicState.change {
                    $0 = BridgeSubsonicView(
                        status: .off,
                        networks: [network],
                        passwordSaved: false
                    )
                }
                app.handle.fakeSettings.answerPassword(
                    with: BridgeSubsonicView(
                        status: .off,
                        networks: [network],
                        passwordSaved: true
                    )
                )
            },
            body: { settings in
                try await settings.submit(
                    "fixture-password",
                    field: "Password",
                    interaction: .settings(.changeSettingsSubsonicPassword),
                    calls: [
                        RecordedCall("setSubsonicPassword", "fixture-password")
                    ]
                ) { () throws in
                    let field = try settings.control(
                        "Password",
                        role: kAXTextFieldRole
                    )
                    #expect(field.placeholder == "••••••••")
                }
            }
        )
    }

    @Test("Leaving the Subsonic username field saves the new username")
    func leavingTheUsernameFieldSavesIt() async throws {
        try await SettingsInteractionWindow.open(.subsonic) { settings in
            try await settings.withKeyFocus {
                try await settings.submit(
                    "listener",
                    field: "Username",
                    interaction: .settings(.leaveSettingsSubsonicName),
                    calls: [RecordedCall("setSubsonicUsername", "listener")],
                    key: .tab
                ) { () throws in
                    let field = try settings.control(
                        "Username",
                        role: kAXTextFieldRole
                    )
                    #expect(field.focused != true)
                    guard case .text(let shown) = field.value else {
                        Issue.record("The Username field has no value")
                        return
                    }
                    #expect(shown == "listener")
                }
            }
        }
    }

    @Test("Submitting a new MCP port shows the server URL at that port")
    func submittingMcpPortShowsTheNewAddress() async throws {
        var config = BridgeConfig.fake()
        config.mcp.enabled = true
        try await SettingsInteractionWindow.open(.automation, config: config) {
            settings in
            try await settings.withKeyFocus {
                let port = try settings.control("Port", role: kAXTextFieldRole)
                try settings.type("47778", into: port)
                try await settings.interact(
                    .settings(.changeSettingsMcpPort),
                    calls: [
                        RecordedCall("setMcpServerConfig", "true, 47778")
                    ]
                ) {
                    try HostedInput.keyDown(.return, in: settings.window)
                } check: {
                    try settings.expectText("http://127.0.0.1:47778/mcp")
                }
            }
        }
    }
}

extension ServerSettingsInteractionTests {
    @Test("A pause while typing the Subsonic password saves nothing")
    func aPauseInThePasswordSavesNothing() async throws {
        let clock = ManualClock()
        try await SettingsInteractionWindow.open(
            .subsonic,
            debounceClock: clock,
            prepare: { app in
                app.handle.fakeSettings.answerPassword(
                    with: BridgeSubsonicView(
                        status: .off,
                        networks: [],
                        passwordSaved: true
                    )
                )
            },
            body: { settings in
                try await settings.withKeyFocus {
                    try settings.type(
                        "fixture-pass",
                        into: settings.control(
                            "Password",
                            role: kAXTextFieldRole
                        )
                    )
                    try await settings.settled()
                    clock.advance(by: CommittedTextField.commitDelay)
                    try await settings.settled()
                    #expect(
                        settings.screen.calls("setSubsonicPassword").isEmpty
                    )

                    // The field still has the typed text, so Return sends the
                    // whole password.
                    try HostedInput.type("word", in: settings.window)
                    try await settings.settled()
                    try await settings.interact(
                        .settings(.changeSettingsSubsonicPassword),
                        calls: [
                            RecordedCall(
                                "setSubsonicPassword",
                                "fixture-password"
                            )
                        ]
                    ) {
                        try HostedInput.keyDown(.return, in: settings.window)
                    } check: {
                        #expect(
                            settings.screen.calls("setSubsonicPassword").count
                                == 1
                        )
                    }
                }
            }
        )
    }

    @Test("The MCP status shows the server once its taken port frees")
    func theStatusShowsTheServerOnceItStarts() async throws {
        var config = BridgeConfig.fake()
        config.mcp.enabled = true
        try await SettingsInteractionWindow.open(
            .automation,
            config: config,
            prepare: { app in
                app.handle.fakeSettings.publishMcpStatus(
                    .error(
                        error: .portInUse(detail: "Test port held elsewhere")
                    )
                )
            },
            body: { settings in
                try settings.expectText("Not running")
                settings.app.handle.fakeSettings.publishMcpStatus(
                    .running(url: "http://127.0.0.1:47777/mcp")
                )
                try await settings.settled("the server's address to show") {
                    try settings.nodes()
                        .contains {
                            $0.textWords == "http://127.0.0.1:47777/mcp"
                        }
                }
                #expect(
                    try !settings.nodes()
                        .contains {
                            $0.textWords?.contains("MCP server could not start")
                                == true
                        }
                )
            }
        )
    }

    @Test("Retry reads the MCP status again after a failure")
    func retryReadsTheMcpStatusAgain() async throws {
        try await SettingsInteractionWindow.open(.automation) { settings in
            try settings.expectText("Disabled")
            settings.app.handle.fakeSettings.failMcpStatus(
                BridgeError.Diagnostic(
                    category: .databaseBusy,
                    detail: "The status cannot be read."
                )
            )
            try await settings.settled("Retry to show") {
                try settings.nodes().contains { $0.controlName == "Retry" }
            }
            let retry = try settings.control("Retry", role: kAXButtonRole)
            try await settings.interact(
                .settings(.retryMcpStatusRead),
                calls: []
            ) {
                try settings.click(retry)
            } check: {
                try settings.expectText("Disabled")
            }
        }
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
            copyText: CopyTextAction {
                copied.append($0)
                return true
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
                try await settings.interact(
                    .settings(.copySettingsSubsonicAddress)
                ) {
                    try settings.click(button)
                } check: {
                    #expect(copied == [address])
                }
            }
        )
    }

    @Test("A refused token copy says so and claims no copy")
    func aRefusedTokenCopySaysSo() async throws {
        try await SettingsInteractionWindow.open(
            .automation,
            copyText: CopyTextAction { _ in false },
            body: { settings in
                try await settings.withKeyFocus {
                    let copy = try settings.control(
                        "Copy token",
                        role: kAXButtonRole
                    )
                    try await settings.interact(
                        .settings(.refuseSettingsTokenCopy),
                        calls: [RecordedCall("getMcpToken")]
                    ) {
                        try settings.click(copy)
                    } check: {
                        let alert = try #require(
                            settings.window.attachedSheet,
                            "The refused copy showed no alert"
                        )
                        try settings.expectLabel(
                            containing: "Could not copy the text. Try again.",
                            in: alert
                        )
                        let spoken = try settings.nodes()
                            .compactMap(\.textWords)
                        #expect(!spoken.contains("Token copied"), "\(spoken)")
                    }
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
                    .settings(.refuseSettingsMcp),
                    calls: [
                        RecordedCall("setMcpServerConfig", "true, 47777")
                    ]
                ) {
                    try settings.click(toggle)
                } check: {
                    try settings.expectSwitch(
                        "Enable MCP server",
                        on: false
                    )
                    try settings.expectLabel(
                        containing: "Could not update MCP settings"
                    )
                }
            }
        )
    }

    @Test("An MCP save that fails after the pane closes shows on an alert")
    func leavingThePaneLeavesTheMcpSaveRunning() async throws {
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
                try await settings.withKeyFocus {
                    let toggle = try settings.control(
                        "Enable MCP server",
                        role: kAXCheckBoxRole
                    )
                    settings.app.line.hold(call: "setMcpServerConfig")
                    try await settings.interact(
                        .leaving(.leaveAutomationPaneWhileSaving),
                        calls: [
                            RecordedCall("setMcpServerConfig", "true, 47777")
                        ]
                    ) {
                        try settings.click(toggle)
                        try await settings.settled("the save to be asked for") {
                            !settings.screen.calls("setMcpServerConfig").isEmpty
                        }
                        try settings.click(
                            settings.control("Appearance", role: kAXButtonRole)
                        )
                        try await settings.settled("Appearance to show") {
                            try settings.nodes()
                                .contains { $0.textWords == "Detail" }
                        }
                        #expect(
                            settings.app.line.handOnHeld(
                                call: "setMcpServerConfig"
                            ),
                            "Leaving the pane ended the save"
                        )
                    } check: {
                        let alert = try #require(
                            settings.window.attachedSheet,
                            "The failed save showed no alert"
                        )
                        try settings.expectLabel(
                            containing: "Could not update MCP settings",
                            in: alert
                        )
                    }
                }
            }
        )
    }

    @Test("A rotated MCP token is stored and copied while the switch saves")
    func turningTheSwitchLeavesTheTokenRotating() async throws {
        var copied: [String] = []
        try await SettingsInteractionWindow.open(
            .automation,
            copyText: CopyTextAction {
                copied.append($0)
                return true
            },
            body: { settings in
                let rotate = try settings.control(
                    "Rotate token",
                    role: kAXButtonRole
                )
                let toggle = try settings.control(
                    "Enable MCP server",
                    role: kAXCheckBoxRole
                )
                settings.app.line.hold(call: "setMcpToken")
                try await settings.interact(
                    .leaving(.switchMcpWhileRotatingToken),
                    calls: [
                        RecordedCall("generateMcpToken"),
                        RecordedCall("setMcpToken", "fixture-token"),
                        RecordedCall("setMcpServerConfig", "true, 47777"),
                    ]
                ) {
                    try settings.click(rotate)
                    try await settings.settled("the token to be stored") {
                        !settings.screen.calls("setMcpToken").isEmpty
                    }
                    try settings.click(toggle)
                    try await settings.settled("the switch to be saved") {
                        !settings.screen.calls("setMcpServerConfig").isEmpty
                    }
                    #expect(
                        settings.app.line.handOnHeld(call: "setMcpToken"),
                        "The switch's save ended the token's rotation"
                    )
                } check: {
                    try settings.expectSwitch("Enable MCP server", on: true)
                    try settings.expectText("Token rotated and copied")
                    #expect(copied == ["fixture-token"])
                }
            }
        )
    }

    @Test("Save sends the MCP port that the person typed")
    func saveSendsTheTypedPort() async throws {
        var config = BridgeConfig.fake()
        config.mcp = BridgeMcpConfig(enabled: true, port: 47777)
        try await SettingsInteractionWindow.open(.automation, config: config) {
            settings in
            try await settings.withKeyFocus {
                try settings.type(
                    "47778",
                    into: settings.control("Port", role: kAXTextFieldRole)
                )
                try await settings.settled()
                let save = try settings.control("Save", role: kAXButtonRole)
                try await settings.interact(
                    .settings(.changeSettingsMcpPort),
                    calls: [
                        RecordedCall("setMcpServerConfig", "true, 47778")
                    ]
                ) {
                    try settings.click(save)
                } check: {
                    try expectValue("47778", field: "Port", in: settings)
                }
            }
        }
    }

    @Test("Details beside a server that did not start says why")
    func detailsSayWhyTheMcpServerFailedToStart() async throws {
        var config = BridgeConfig.fake()
        config.mcp.enabled = true
        try await SettingsInteractionWindow.open(
            .automation,
            config: config,
            prepare: { app in
                app.handle.fakeSettings.publishMcpStatus(
                    .error(error: .bindFailed(detail: "Permission denied"))
                )
            },
            body: { settings in
                try await settings.withKeyFocus {
                    let details = try settings.control(
                        "Details",
                        role: kAXButtonRole
                    )
                    try await settings.interact(
                        .settings(.openSettingsServerFailureDetails)
                    ) {
                        try settings.click(details)
                        _ = try await settings.screen.openSheet()
                    } check: {
                        try settings.expectLabel(
                            containing: "Permission denied",
                            in: try #require(settings.window.attachedSheet)
                        )
                    }
                }
            }
        )
    }

    @Test("Copy token copies the MCP token and says so")
    func copyingTheMcpTokenCopiesIt() async throws {
        var copied: [String] = []
        try await SettingsInteractionWindow.open(
            .automation,
            copyText: CopyTextAction {
                copied.append($0)
                return true
            },
            body: { settings in
                let copy = try settings.control(
                    "Copy token",
                    role: kAXButtonRole
                )
                try await settings.interact(
                    .settings(.copySettingsMcpToken),
                    calls: [RecordedCall("getMcpToken")]
                ) {
                    try settings.click(copy)
                } check: {
                    try settings.expectText("Token copied")
                    #expect(copied == ["fixture-token"])
                }
            }
        )
    }

    @Test("Opening another pane saves the typed username")
    func leavingThePaneSavesTheTypedUsername() async throws {
        try await SettingsInteractionWindow.open(.subsonic) { settings in
            try await settings.withKeyFocus {
                try settings.type(
                    "listener",
                    into: settings.control("Username", role: kAXTextFieldRole)
                )
                try await settings.settled()
                try await settings.interact(
                    .settings(.openAboutSettings),
                    calls: [RecordedCall("setSubsonicUsername", "listener")]
                ) {
                    try settings.click(
                        settings.control("About", role: kAXButtonRole)
                    )
                } check: {
                    try settings.expectText("Check for updates…")
                }
            }
        }
    }

    @Test("An emptied password field saves nothing and shows the saved dots")
    func anEmptiedPasswordFieldSavesNothing() async throws {
        let refusal = BridgeError.Diagnostic(
            category: .config,
            detail: "Test configuration refusal"
        )
        let line = try #require(DisplayError(refusal)).line
        try await SettingsInteractionWindow.open(
            .subsonic,
            prepare: { app in
                app.handle.fakeSettings.subsonicState.change {
                    $0 = BridgeSubsonicView(
                        status: .off,
                        networks: [],
                        passwordSaved: true
                    )
                }
                app.handle.fakeSettings.passwordWriteError.change {
                    $0 = refusal
                }
            },
            body: { settings in
                try await settings.withKeyFocus {
                    try await settings.submit(
                        "fixture-password",
                        field: "Password",
                        interaction: .settings(.changeSettingsSubsonicPassword),
                        calls: [
                            RecordedCall(
                                "setSubsonicPassword",
                                "fixture-password"
                            )
                        ]
                    ) {}
                    try await settings.screen.closeAlert(saying: line)
                    // Select the whole field and delete it.
                    try settings.type(
                        "",
                        into: settings.control(
                            "Password",
                            role: kAXTextFieldRole
                        )
                    )
                    try settings.screen.key(.delete)
                    try await settings.settled()
                    try await settings.interact(
                        .settings(.leaveSettingsSubsonicEmptiedPassword)
                    ) {
                        try settings.screen.key(.tab)
                    } check: {
                        let field = try settings.control(
                            "Password",
                            role: kAXTextFieldRole
                        )
                        #expect(field.placeholder == "••••••••")
                        #expect(settings.window.attachedSheet == nil)
                    }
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

extension ServerSettingsInteractionTests {
    @Test(
        "A turned MCP switch draws the person's choice once",
        arguments: [true, false]
    )
    func aTurnedMcpSwitchDrawsTheChoiceOnce(_ chosen: Bool) async throws {
        var config = BridgeConfig.fake()
        config.mcp.enabled = !chosen
        try await SettingsInteractionWindow.open(.automation, config: config) {
            settings in
            let url = "http://127.0.0.1:47777/mcp"
            try settings.expectText(chosen ? "Disabled" : url)
            var drawn = try await DrawnMcpSwitch(in: settings)
            try await settings.interact(
                .settings(.toggleSettingsMcp),
                calls: [
                    RecordedCall("setMcpServerConfig", "\(chosen), 47777")
                ]
            ) {
                try await drawn.turn()
                // The save is still running, so the status is the old one.
                try settings.expectText(chosen ? "Disabled" : url)
                while try await drawn.takeAnswer() {}
            } check: {
                #expect(drawn.values == [!chosen, chosen])
                try settings.expectText(chosen ? url : "Disabled")
            }
        }
    }

    @Test("Two turns of the MCP switch before a save returns draw each once")
    func twoTurnsOfTheMcpSwitchDrawEachChoiceOnce() async throws {
        try await SettingsInteractionWindow.open(.automation) { settings in
            var drawn = try await DrawnMcpSwitch(in: settings)
            try await settings.interact(
                .settings(.toggleSettingsMcpWhileSaving),
                calls: [
                    RecordedCall("setMcpServerConfig", "true, 47777"),
                    RecordedCall("setMcpServerConfig", "false, 47777"),
                ]
            ) {
                try await drawn.turn()
                // The first save writes its row, and returns only after the
                // app has read it.
                try #require(try await drawn.takeAnswer())
                try await drawn.turn()
                while try await drawn.takeAnswer() {}
            } check: {
                #expect(drawn.values == [false, true, false])
                try settings.expectText("Disabled")
            }
        }
    }
}

extension ServerSettingsInteractionTests {
    @Test("A port typed with zeros in front is the number it writes")
    func aPortWithLeadingZerosIsTheNumberItWrites() async throws {
        var config = BridgeConfig.fake()
        config.subsonic.port = 8080
        try await SettingsInteractionWindow.open(.subsonic, config: config) {
            settings in
            try await settings.withKeyFocus {
                try await settings.submit(
                    "08080",
                    field: "Port",
                    interaction: .settings(.leaveSettingsSubsonicPort),
                    calls: [],
                    key: .tab
                ) { () throws in
                    try expectValue("8080", field: "Port", in: settings)
                }
                try await settings.submit(
                    "08081",
                    field: "Port",
                    interaction: .settings(.leaveSettingsSubsonicPort),
                    calls: [RecordedCall("setSubsonicPort", "8081")],
                    key: .tab
                ) { () throws in
                    try expectValue("8081", field: "Port", in: settings)
                }
            }
        }
    }

    @Test("A pause in a port keeps its typed zeros on screen")
    func aPauseInAPortKeepsItsZerosOnScreen() async throws {
        var config = BridgeConfig.fake()
        config.subsonic.port = 8080
        let clock = ManualClock()
        try await SettingsInteractionWindow.open(
            .subsonic,
            config: config,
            debounceClock: clock
        ) { settings in
            try await settings.withKeyFocus {
                try settings.type(
                    "080",
                    into: settings.control("Port", role: kAXTextFieldRole)
                )
                try await settings.settled()
                try await settings.interact(
                    .settings(.pauseInSettingsSubsonicPort),
                    calls: [RecordedCall("setSubsonicPort", "80")]
                ) {
                    clock.advance(by: CommittedTextField.commitDelay)
                } check: {
                    try expectValue("080", field: "Port", in: settings)
                }
                try await settings.interact(
                    .settings(.leaveSettingsSubsonicPort)
                ) {
                    try HostedInput.keyDown(.tab, in: settings.window)
                } check: {
                    try expectValue("80", field: "Port", in: settings)
                }
            }
        }
    }

    @Test("Saving an MCP port typed with zeros in front shows its number")
    func savingAPortWithLeadingZerosShowsItsNumber() async throws {
        var config = BridgeConfig.fake()
        config.mcp.port = 8080
        try await SettingsInteractionWindow.open(.automation, config: config) {
            settings in
            try await settings.withKeyFocus {
                try await settings.submit(
                    "08080",
                    field: "Port",
                    interaction: .settings(.changeSettingsMcpPort),
                    calls: [
                        RecordedCall("setMcpServerConfig", "false, 8080")
                    ]
                ) { () throws in
                    try expectValue("8080", field: "Port", in: settings)
                }
            }
        }
    }
}

/// The values that the MCP switch draws in turn, a repeat of the value before
/// it left out.
@MainActor
private struct DrawnMcpSwitch {
    private let settings: SettingsInteractionWindow
    private(set) var values: [Bool] = []

    init(in settings: SettingsInteractionWindow) async throws {
        self.settings = settings
        try await read()
    }

    mutating func turn() async throws {
        try settings.click(toggle())
        try await read()
    }

    /// Has the fake core hand on the answer that it owes first, and returns
    /// whether it owed one.
    mutating func takeAnswer() async throws -> Bool {
        guard settings.app.line.handOnNext() else { return false }
        try await read()
        return true
    }

    private func toggle() throws -> AccessibilityTree.Node {
        try settings.control("Enable MCP server", role: kAXCheckBoxRole)
    }

    /// Records what the switch draws once the app has taken what the fake core
    /// handed on.
    private mutating func read() async throws {
        try await Wait.untilTaken(
            window: settings.window,
            fake: settings.app.line
        )
        guard case .number(let value) = try toggle().value else {
            Issue.record("The MCP switch has no value")
            return
        }
        if values.last != (value == 1) {
            values.append(value == 1)
        }
    }
}

extension SettingsInteractionWindow {
    fileprivate func submit(
        _ text: String,
        field name: String,
        interaction: Interaction,
        calls: [RecordedCall],
        key: HostedInput.Key = .return,
        check: () throws -> Void
    ) async throws {
        let field = try control(name, role: kAXTextFieldRole)
        try type(text, into: field)
        try await settled()
        try await interact(interaction, calls: calls) {
            try HostedInput.keyDown(key, in: window)
        } check: {
            try check()
        }
    }
}
