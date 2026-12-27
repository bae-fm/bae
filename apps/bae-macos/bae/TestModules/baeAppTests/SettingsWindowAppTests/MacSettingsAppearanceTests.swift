import AppKit
import BaeKit
import FakeCore
import Testing

@testable import SettingsWindow
@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeSettingsTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

@MainActor
@Suite("Appearance settings interactions")
struct MacSettingsAppearanceTests {
    @Test("Choosing Dark shows Dark in the Theme pop-up")
    func choosingDarkShowsTheNewTheme() async throws {
        try await SettingsInteractionWindow.open(appearance: .light) {
            settings in
            try await settings.withKeyFocus {
                try settings.expectChoice("Light", in: "Theme")
                try await settings.choose(
                    "Dark",
                    in: "Theme",
                    .settings(.changeSettingsTheme)
                )
            }
        }
    }

    /// Spec, Appendix C: a choice of Theme changes each open window.
    @Test("Choosing Dark turns the library's window and Settings dark once")
    func themeAcrossWindowsUpdatesOnce() async throws {
        try await SettingsInteractionWindow.open(
            appearance: .light,
            withMainWindow: true
        ) { settings in
            let windows = [try #require(settings.main), settings.window]
            #expect(windows.map(Self.scheme) == [.aqua, .aqua])
            try await settings.withKeyFocus {
                try await settings.choose(
                    "Dark",
                    in: "Theme",
                    .settings(.changeSettingsThemeBesideTheLibrary)
                )
            }
            #expect(windows.map(Self.scheme) == [.darkAqua, .darkAqua])
        }
    }

    private static func scheme(of window: NSWindow) -> NSAppearance.Name? {
        window.effectiveAppearance.bestMatch(from: [.aqua, .darkAqua])
    }

    @Test("Choosing Slate shows Slate in the Tone pop-up")
    func choosingSlateShowsTheNewTone() async throws {
        try await SettingsInteractionWindow.open { settings in
            try await settings.withKeyFocus {
                try settings.expectChoice("Plum", in: "Tone")
                try await settings.choose(
                    "Slate",
                    in: "Tone",
                    .settings(.changeSettingsTone)
                )
            }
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
            try await settings.interact(.settings(.changeSettingsAccent)) {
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
                .albumDetail(.changeAlbumDetail),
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
            prepare: { app in
                app.handle.fakeSettings.detailWriteError.change {
                    $0 = .Diagnostic(
                        category: .config,
                        detail: "Test write refusal"
                    )
                }
            },
            body: { settings in
                try await settings.withKeyFocus {
                    #expect(
                        try settings.radio("Less", in: "Detail")
                            .isAccessibilitySelected()
                    )
                    let point = try settings.point(
                        of: settings.radio("More", in: "Detail")
                    )
                    try await settings.interactHolding(
                        .settings(.refuseAlbumDetail),
                        call: RecordedCall("setAlbumHeadDetail", "more")
                    ) {
                        try HostedInput.click(at: point, in: settings.window)
                    } whileHeld: { () throws in
                        #expect(
                            try settings.radio("More", in: "Detail")
                                .isAccessibilitySelected()
                        )
                    } check: { () throws in
                        #expect(
                            try settings.radio("Less", in: "Detail")
                                .isAccessibilitySelected()
                        )
                        #expect(settings.window.attachedSheet != nil)
                    }
                }
            }
        )
    }
}
