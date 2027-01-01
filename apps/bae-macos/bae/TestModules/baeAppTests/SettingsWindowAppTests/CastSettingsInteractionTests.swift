import AppKit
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

@MainActor
@Suite("Receiver interactions in Playback settings")
struct CastSettingsInteractionTests {
    private static let receiver = BridgeCastReceiver(
        id: "receiver",
        name: "Test Room",
        kind: .cast,
        model: "Test Model",
        address: "192.0.2.27",
        takesVolume: true
    )

    @Test("Clicking a receiver shows Playing on its row")
    func playingOnAReceiverUpdatesItsRow() async throws {
        try await withReceiver(playing: false) { settings in
            let name = try #require(
                settings.nodes().first { $0.textWords == Self.receiver.name }
            )
            try await settings.reveal(name)
            let row = try #require(
                settings.nodes().first { $0.textWords == Self.receiver.name }
            )
            try await settings.withKeyFocus {
                try await settings.interactHolding(
                    .settings(.playOnSettingsReceiver),
                    call: RecordedCall("castTo", Self.receiver.id)
                ) {
                    try settings.click(row)
                } check: {
                    try settings.expectText("Playing")
                }
            }
        }
    }

    @Test("A receiver whose owner decides on the cast says so on its row")
    func aReceiversOwnerDecidingShowsOnItsRow() async throws {
        try await withReceiver(playing: false) { settings in
            let line = settings.app.line
            settings.app.handle.fakePlayback.seedReceiverOwnerDecision(
                of: Self.receiver.id
            )
            try await settings.reveal(
                #require(
                    settings.nodes()
                        .first { $0.textWords == Self.receiver.name }
                )
            )
            let row = try #require(
                settings.nodes().first { $0.textWords == Self.receiver.name }
            )
            line.hold(call: "receiverDecision")
            try await settings.withKeyFocus {
                try await settings.interact(
                    .settings(.playOnReceiverWhileItsOwnerDecides),
                    calls: [RecordedCall("castTo", Self.receiver.id)]
                ) {
                    try settings.click(row)
                    try await settings.settled("the row to say who decides") {
                        try settings.nodes()
                            .contains {
                                $0.textWords == "Accept on Test Room…"
                            }
                    }
                    line.release(call: "receiverDecision")
                } check: {
                    try settings.expectText("Playing")
                }
            }
        }
    }

    @Test("Disconnect in the receiver menu restores the receiver kind")
    func disconnectingShowsTheReceiverKind() async throws {
        try await withReceiver(playing: true) { settings in
            try await settings.reveal("More", role: kAXPopUpButtonRole)
            let more = try settings.control("More", role: kAXPopUpButtonRole)
            try await settings.withKeyFocus {
                try await settings.interact(
                    .settings(.disconnectSettingsReceiver),
                    calls: [RecordedCall("stopCasting")]
                ) {
                    try settings.click(more)
                    try OpenMenu.press("Disconnect")
                } check: {
                    try settings.expectText("Chromecast")
                }
            }
        }
    }

    @Test("Details opens the receiver popover")
    func openingDetailsShowsTheReceiverPopover() async throws {
        try await withReceiver(playing: false) { settings in
            try await settings.reveal("More", role: kAXPopUpButtonRole)
            let more = try settings.control("More", role: kAXPopUpButtonRole)
            try await settings.withKeyFocus {
                var opened: NSWindow?
                try await settings.interact(
                    .settings(.showSettingsReceiverDetails)
                ) {
                    try settings.click(more)
                    try OpenMenu.press("Details…")
                } check: {
                    opened = settings.window.childWindows?
                        .first { $0.isKeyWindow }
                }
                let popover = try #require(opened)
                try await Wait.untilListed(popover)
                let tree = try settings.nodes(in: popover)
                let words = tree.compactMap {
                    $0.textWords ?? $0.controlName
                }
                for expected in [
                    Self.receiver.name, "Chromecast", "Test Model",
                    Self.receiver.address,
                ] {
                    #expect(
                        words.contains { $0.contains(expected) },
                        "The Details popover should show \(expected). Its tree was \(tree)."
                    )
                }
            }
        }
    }

    @Test("Turning Play on off during a cast asks before disconnecting")
    func turningOffWhilePlayingShowsTheReceiverName() async throws {
        try await withReceiver(playing: true) { settings in
            try await settings.withKeyFocus {
                let toggle = try settings.control(
                    "Play on other devices",
                    role: kAXCheckBoxRole
                )
                try await settings.interact(
                    .settings(.askToDisableSettingsCast)
                ) {
                    try settings.click(toggle)
                } check: {
                    let sheet = try #require(settings.window.attachedSheet)
                    try settings.expectText(
                        "Stop playing on Test Room?",
                        in: sheet
                    )
                    try settings.expectSwitch("Play on other devices", on: true)
                }
            }
        }
    }

    @Test("Confirming Turn off disconnects and hides the conversion setting")
    func confirmingTurnOffHidesTheReceiverSettings() async throws {
        try await withReceiver(playing: true) { settings in
            try await settings.withKeyFocus {
                try settings.expectText(Self.receiver.name)
                try settings.click(
                    settings.control(
                        "Play on other devices",
                        role: kAXCheckBoxRole
                    )
                )
                try await settings.settled()
                let sheet = try #require(settings.window.attachedSheet)
                let confirm = try settings.control(
                    "Turn off",
                    role: kAXButtonRole,
                    in: sheet
                )
                try await settings.interact(
                    .settings(.confirmDisableSettingsCast),
                    calls: [RecordedCall("setCastEnabled", "false")]
                ) {
                    try settings.click(confirm, in: sheet)
                } check: {
                    #expect(settings.window.attachedSheet == nil)
                    try settings.expectSwitch(
                        "Play on other devices",
                        on: false
                    )
                    let controls = try settings.nodes()
                    #expect(
                        !controls.contains {
                            $0.textWords == Self.receiver.name
                        }
                    )
                    #expect(
                        !controls.contains { $0.controlName == "Convert to" }
                    )
                }
            }
        }
    }

    private func withReceiver(
        playing: Bool,
        _ body: (SettingsInteractionWindow) async throws -> Void
    ) async throws {
        var config = BridgeConfig.fake()
        config.castEnabled = true
        try await SettingsInteractionWindow.open(
            .playback,
            config: config,
            prepare: { app in
                app.handle.fakePlayback.seedCastReceivers([
                    BridgeListedCastReceiver(
                        receiver: Self.receiver,
                        isCasting: playing
                    )
                ])
            },
            body: body
        )
    }
}
