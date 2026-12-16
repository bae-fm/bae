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
            let line = settings.app.line
            let call = RecordedCall("castTo", Self.receiver.id)
            line.hold(call: call.name)
            defer { line.handOnHeld(call: call.name) }
            try await settings.interact(.playOnSettingsReceiver, calls: [call])
            {
                try settings.click(row)
                try await Wait.untilSettled(
                    "the receiver to connect",
                    window: settings.window,
                    fake: line
                ) { line.calls.all.contains(call) }
                try #require(line.handOnHeld(call: call.name))
            } check: {
                try settings.expectText("Playing")
            }
        }
    }

    @Test("Disconnect in the receiver menu restores the receiver kind")
    func disconnectingShowsTheReceiverKind() async throws {
        try await withReceiver(playing: true) { settings in
            try await settings.reveal("More", role: kAXPopUpButtonRole)
            let more = try settings.control("More", role: kAXPopUpButtonRole)
            try await settings.interact(
                .disconnectSettingsReceiver,
                calls: [RecordedCall("stopCasting")]
            ) {
                try settings.click(more)
                try settings.pressMenuItem("Disconnect")
            } check: {
                try settings.expectText("Chromecast")
            }
        }
    }

    @Test("Details opens the receiver popover")
    func openingDetailsShowsTheReceiverPopover() async throws {
        try await withReceiver(playing: false) { settings in
            try await settings.reveal("More", role: kAXPopUpButtonRole)
            let more = try settings.control("More", role: kAXPopUpButtonRole)
            try await settings.interact(.showSettingsReceiverDetails) {
                try settings.click(more)
                try settings.pressMenuItem("Details…")
            } check: {
                #expect(
                    settings.window.childWindows?.contains(where: \.isVisible)
                        == true
                )
                #expect(
                    settings.counter.work(of: "CastReceiverDetails")?.bodies
                        == 1
                )
            }
        }
    }

    @Test("Turning Play on off during a cast asks before disconnecting")
    func turningOffWhilePlayingShowsTheReceiverName() async throws {
        try await withReceiver(playing: true) { settings in
            let toggle = try settings.control(
                "Play on other devices",
                role: kAXCheckBoxRole
            )
            try await settings.interact(.askToDisableSettingsCast) {
                try settings.click(toggle)
            } check: {
                let sheet = try #require(settings.window.attachedSheet)
                try settings.expectText("Stop playing on Test Room?", in: sheet)
                try settings.expectSwitch("Play on other devices", on: true)
            }
        }
    }

    @Test("Confirming Turn off disconnects and hides the conversion setting")
    func confirmingTurnOffHidesTheReceiverSettings() async throws {
        try await withReceiver(playing: true) { settings in
            try settings.click(
                settings.control("Play on other devices", role: kAXCheckBoxRole)
            )
            try await settings.settled()
            let sheet = try #require(settings.window.attachedSheet)
            let confirm = try settings.control(
                "Turn off",
                role: kAXButtonRole,
                in: sheet
            )
            try await settings.interact(
                .confirmDisableSettingsCast,
                calls: [RecordedCall("setCastEnabled", "false")]
            ) {
                try settings.click(confirm, in: sheet)
            } check: {
                try settings.expectSwitch("Play on other devices", on: false)
                let controls = try settings.nodes()
                #expect(!controls.contains { $0.controlName == "Convert to" })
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
                app.handle.fakePlayback.castReceivers = [
                    BridgeListedCastReceiver(
                        receiver: Self.receiver,
                        isCasting: playing
                    )
                ]
            },
            body: body
        )
    }
}
