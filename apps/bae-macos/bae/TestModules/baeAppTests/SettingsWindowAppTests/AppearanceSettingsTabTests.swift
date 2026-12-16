import AppKit
import BaeKit
import FakeCore
import Testing

@testable import SettingsWindow
@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

@MainActor
@Suite("Appearance settings interactions")
struct AppearanceSettingsTabTests {
    @Test("Choosing Dark shows Dark in the Theme pop-up")
    func choosingDarkShowsTheNewTheme() async throws {
        try await SettingsInteractionWindow.open(appearance: .light) {
            settings in
            try settings.expectChoice("Light", in: "Theme")
            try await settings.choose("Dark", in: "Theme", .changeSettingsTheme)
        }
    }

    @Test("Choosing Slate shows Slate in the Tone pop-up")
    func choosingSlateShowsTheNewTone() async throws {
        try await SettingsInteractionWindow.open { settings in
            try settings.expectChoice("Plum", in: "Tone")
            try await settings.choose("Slate", in: "Tone", .changeSettingsTone)
        }
    }

    @Test("Clicking the Mint swatch selects its radio button")
    func clickingMintSelectsItsSwatch() async throws {
        try await SettingsInteractionWindow.open { settings in
            #expect(
                try settings.radio("Pink", in: "Accent")
                    .isAccessibilitySelected()
            )
            let point = try settings.point(
                of: settings.radio("Mint", in: "Accent")
            )
            try await settings.interact(.changeSettingsAccent) {
                try HostedInput.click(at: point, in: settings.window)
            } check: { () throws in
                #expect(
                    try settings.radio("Mint", in: "Accent")
                        .isAccessibilitySelected()
                )
                #expect(
                    try !settings.radio("Pink", in: "Accent")
                        .isAccessibilitySelected()
                )
            }
        }
    }

    @Test("Clicking More selects the stored album Detail choice")
    func clickingMoreShowsTheSavedDetail() async throws {
        try await SettingsInteractionWindow.open { settings in
            #expect(
                try settings.radio("Less", in: "Detail")
                    .isAccessibilitySelected()
            )
            let point = try settings.point(
                of: settings.radio("More", in: "Detail")
            )
            try await settings.interact(
                .changeAlbumDetail,
                calls: [RecordedCall("setAlbumHeadDetail", "more")]
            ) {
                try HostedInput.click(at: point, in: settings.window)
            } check: { () throws in
                #expect(
                    try settings.radio("More", in: "Detail")
                        .isAccessibilitySelected()
                )
            }
        }
    }

    @Test("A refused Detail choice restores Less and shows an error")
    func refusedDetailRestoresTheStoredChoice() async throws {
        try await SettingsInteractionWindow.open(
            animatesSystemAlerts: false,
            prepare: { app in
                app.handle.fakeSettings.detailWriteError.change {
                    $0 = .Diagnostic(
                        category: .config,
                        detail: "Test write refusal"
                    )
                }
            },
            body: { settings in
                let method = "setAlbumHeadDetail"
                let line = settings.app.line
                let call = RecordedCall(method, "more")
                line.hold(call: method)
                defer { line.handOnHeld(call: method) }
                #expect(
                    try settings.radio("Less", in: "Detail")
                        .isAccessibilitySelected()
                )
                let more = try settings.radio("More", in: "Detail")
                try await settings.interact(.refuseAlbumDetail, calls: [call]) {
                    try #require(more.accessibilityPerformPress())
                    try await Wait.until("the Detail write to reach the fake") {
                        line.calls.all.contains(call)
                    }
                    try await settings.settled()
                    let pending = try settings.radio("More", in: "Detail")
                    #expect(pending.isAccessibilitySelected())
                    try #require(line.handOnHeld(call: method))
                } check: { () throws in
                    #expect(
                        try settings.radio("Less", in: "Detail")
                            .isAccessibilitySelected()
                    )
                    #expect(settings.window.attachedSheet != nil)
                }
            }
        )
    }
}
