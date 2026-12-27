import AppKit
import ApplicationServices
import BaeKit
import FakeCore
import Testing

@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeSettingsTestSupport
@testable import baeWorkBudgets

@MainActor
@Suite("Playback settings interactions")
struct PlaybackSettingsInteractionTests {
    /// What core refuses a write of this suite with.
    private static let refusal = BridgeError.Diagnostic(
        category: .config,
        detail: "Test write refusal"
    )

    private static let offLabel = "Off Plays every file as it is."
    private static let trackLabel =
        "Per track Evens out every track; use it for shuffle and playlists."
    private static let albumLabel =
        "Per album Keeps an album’s quiet and loud songs as the artist set them and evens out one album against another."

    @Test("Turning on pauses enables the resume countdown pop-up")
    func enablingPausesEnablesTheCountdown() async throws {
        try await SettingsInteractionWindow.open(.playback) { settings in
            try await settings.changeSwitch(
                "Pause between sides and discs",
                to: true,
                .settings(.toggleSettingsSidePause),
                calls: [RecordedCall("setPauseBetweenSides", "true")]
            ) { () throws in
                #expect(
                    try settings.control(
                        "Resume automatically",
                        role: kAXPopUpButtonRole
                    )
                    .enabled
                )
            }
        }
    }

    @Test("Changing the countdown shows when playback will resume")
    func changingCountdownShowsTheNewDelay() async throws {
        var config = BridgeConfig.fake()
        config.pauseBetweenSides = true
        try await SettingsInteractionWindow.open(.playback, config: config) {
            settings in
            try await settings.withKeyFocus {
                try settings.expectChoice("Never", in: "Resume automatically")
                try await settings.choose(
                    "After 15 seconds",
                    in: "Resume automatically",
                    .settings(.changeSettingsSideCountdown),
                    calls: [RecordedCall("setSidePauseCountdown", "seconds15")]
                )
            }
        }
    }

    @Test("Turning on restoration selects Restore on launch")
    func enablingRestorationSelectsTheSwitch() async throws {
        try await SettingsInteractionWindow.open(.playback) { settings in
            try await settings.changeSwitch(
                "Restore on launch",
                to: true,
                .settings(.toggleSettingsRestorePlayback)
            )
        }
    }

    @Test("Choosing Per track selects its loudness radio button")
    func choosingPerTrackSelectsIt() async throws {
        try await SettingsInteractionWindow.open(.playback) { settings in
            let radio = try settings.expectChoiceState(
                Self.trackLabel,
                role: kAXRadioButtonRole,
                selected: false
            )
            try await settings.interact(
                .settings(.changeSettingsLoudness),
                calls: [RecordedCall("setLoudness", "track")]
            ) {
                try settings.click(radio)
            } check: { () throws in
                try settings.expectChoiceState(
                    Self.trackLabel,
                    role: kAXRadioButtonRole,
                    selected: true
                )
            }
        }
    }

    @Test("A refused loudness choice says why and keeps the stored choice")
    func aRefusedLoudnessWriteShowsWhy() async throws {
        try await SettingsInteractionWindow.open(.playback) { settings in
            settings.app.handle.fakeSettings.loudnessWriteErrors.change {
                $0[.off] = Self.refusal
            }
            let off = try settings.expectChoiceState(
                Self.offLabel,
                role: kAXRadioButtonRole,
                selected: false
            )
            try await settings.withKeyFocus {
                try await settings.interact(
                    .settings(.refuseSettingsLoudness),
                    calls: [RecordedCall("setLoudness", "off")]
                ) {
                    try settings.click(off)
                    try await settings.settled("the alert to open") {
                        settings.window.attachedSheet != nil
                    }
                } check: {
                    let alert = try #require(settings.window.attachedSheet)
                    _ = try settings.control(
                        "Copy details",
                        role: kAXButtonRole,
                        in: alert
                    )
                    try settings.expectChoiceState(
                        Self.albumLabel,
                        role: kAXRadioButtonRole,
                        selected: true
                    )
                }
            }
        }
    }

    @Test("A refused loudness write that a later choice replaced shows nothing")
    func aReplacedLoudnessWriteShowsNoFailure() async throws {
        try await SettingsInteractionWindow.open(.playback) { settings in
            let line = settings.app.line
            settings.app.handle.fakeSettings.loudnessWriteErrors.change {
                $0[.off] = Self.refusal
            }
            let writes = { settings.screen.calls("setLoudness").count }
            let off = try settings.control(
                Self.offLabel,
                role: kAXRadioButtonRole
            )
            let track = try settings.control(
                Self.trackLabel,
                role: kAXRadioButtonRole
            )
            line.hold(call: "setLoudness")
            try await settings.interact(
                .settings(.replaceSettingsLoudness),
                calls: [
                    RecordedCall("setLoudness", "off"),
                    RecordedCall("setLoudness", "track"),
                ]
            ) {
                try settings.click(off)
                try await settings.settled("Off to be written") {
                    writes() == 1
                }
                try settings.click(track)
                try await settings.settled("Per track to be written") {
                    writes() == 2
                }
                line.release(call: "setLoudness")
            } check: {
                #expect(settings.window.attachedSheet == nil)
                try settings.expectChoiceState(
                    Self.trackLabel,
                    role: kAXRadioButtonRole,
                    selected: true
                )
            }
        }
    }

    @Test(
        "Turning on Play on other devices shows the receiver search and conversion format"
    )
    func turningOnPlayOnShowsReceiversAndFormat() async throws {
        try await SettingsInteractionWindow.open(.playback) { settings in
            try await settings.changeSwitch(
                "Play on other devices",
                to: true,
                .settings(.enableSettingsCast),
                calls: [RecordedCall("setCastEnabled", "true")]
            ) {
                try settings.expectChoice("MP3", in: "Convert to")
            }
        }
    }

    @Test("Turning off Play on other devices hides the conversion format")
    func turningOffPlayOnHidesTheFormat() async throws {
        var config = BridgeConfig.fake()
        config.castEnabled = true
        try await SettingsInteractionWindow.open(.playback, config: config) {
            settings in
            try await settings.changeSwitch(
                "Play on other devices",
                to: false,
                .settings(.disableSettingsCast),
                calls: [RecordedCall("setCastEnabled", "false")]
            ) { () throws in
                #expect(
                    try !settings.nodes()
                        .contains { $0.controlName == "Convert to" }
                )
            }
        }
    }

    @Test("Choosing lossless WAV shows WAV in the conversion pop-up")
    func choosingWavShowsTheNewFormat() async throws {
        var config = BridgeConfig.fake()
        config.castEnabled = true
        try await SettingsInteractionWindow.open(.playback, config: config) {
            settings in
            try await settings.reveal("Convert to", role: kAXPopUpButtonRole)
            try await settings.withKeyFocus {
                try await settings.choose(
                    "WAV (lossless)",
                    in: "Convert to",
                    .settings(.changeSettingsCastFormat),
                    calls: [RecordedCall("setCastTranscodeFormat", "wav")]
                )
            }
        }
    }
}
