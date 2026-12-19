import AppKit
import ApplicationServices
import BaeKit
import FakeCore
import Testing

@testable import ShotsHarness
@testable import baeAppTestSupport
@testable import baeWorkBudgets

@MainActor
@Suite("Playback settings interactions")
struct PlaybackSettingsInteractionTests {
    @Test("Turning on pauses enables the resume countdown pop-up")
    func enablingPausesEnablesTheCountdown() async throws {
        try await SettingsInteractionWindow.open(.playback) { settings in
            try await settings.changeSwitch(
                "Pause between sides and discs",
                to: true,
                .toggleSettingsSidePause,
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
                    .changeSettingsSideCountdown,
                    calls: [RecordedCall("setSidePauseCountdown", "seconds15")]
                )
            }
        }
    }

    @Test("Turning on restoration selects Restore on launch")
    func enablingRestorationSelectsTheSwitch() async throws {
        try await SettingsInteractionWindow.open(.playback) { settings in
            try await settings.withKeyFocus {
                try await settings.changeSwitch(
                    "Restore on launch",
                    to: true,
                    .toggleSettingsRestorePlayback
                )
            }
        }
    }

    @Test("Choosing Per track selects its loudness radio button")
    func choosingPerTrackSelectsIt() async throws {
        let label =
            "Per track Evens out every track; use it for shuffle and playlists."
        try await SettingsInteractionWindow.open(.playback) { settings in
            let radio = try settings.expectChoiceState(
                label,
                role: kAXRadioButtonRole,
                selected: false
            )
            try await settings.interact(
                .changeSettingsLoudness,
                calls: [RecordedCall("setLoudness", "track")]
            ) {
                try settings.click(radio)
            } check: { () throws in
                try settings.expectChoiceState(
                    label,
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
                .enableSettingsCast,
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
                .disableSettingsCast,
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
                    .changeSettingsCastFormat,
                    calls: [RecordedCall("setCastTranscodeFormat", "wav")]
                )
            }
        }
    }
}
