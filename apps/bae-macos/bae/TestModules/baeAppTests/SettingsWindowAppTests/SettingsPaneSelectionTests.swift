import ApplicationServices
import BaeKit
import Combine
import FakeCore
import Foundation
import Testing

@testable import MacServices
@testable import SettingsWindow
@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeSettingsTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

@MainActor
@Suite("Selecting a Settings pane")
struct SettingsPaneSelectionTests {
    struct Pane: Sendable {
        let name: String
        let content: String
        let interaction: Interaction
        var start: SettingsPage { name == "Appearance" ? .about : .appearance }
    }

    @Test(
        "Clicking a sidebar button selects it and shows its pane",
        arguments: [
            Pane(
                name: "Appearance",
                content: "Detail",
                interaction: .settings(.openAppearanceSettings)
            ),
            Pane(
                name: "Playback",
                content: "Loudness",
                interaction: .settings(.openPlaybackSettings)
            ),
            Pane(
                name: "Transfers",
                content: "Uploads at once",
                interaction: .settings(.openTransfersSettings)
            ),
            Pane(
                name: "Import",
                content: "Identify automatically",
                interaction: .settings(.openImportSettings)
            ),
            Pane(
                name: "Save as",
                content: "Formats",
                interaction: .settings(.openSaveAsSettings)
            ),
            Pane(
                name: "Subsonic",
                content: "Sign-in",
                interaction: .settings(.openSubsonicSettings)
            ),
            Pane(
                name: "Automation",
                content: "Status",
                interaction: .settings(.openAutomationSettings)
            ),
            Pane(
                name: "About",
                content: "About",
                interaction: .settings(.openAboutSettings)
            ),
        ]
    )
    func clickingAPaneShowsItsContents(_ pane: Pane) async throws {
        try await SettingsInteractionWindow.open(pane.start) { settings in
            let button = try settings.control(pane.name, role: kAXButtonRole)
            #expect(button.selected != true)
            let calls: [RecordedCall]
            switch pane.interaction {
            case .settings(.openPlaybackSettings):
                calls = [RecordedCall("startCastDiscovery", "settingsPage")]
            case .settings(.openImportSettings):
                calls = [RecordedCall("revalidateDiscogsToken")]
            default:
                calls = []
            }
            try await settings.interact(pane.interaction, calls: calls) {
                try settings.click(button)
            } check: { () throws in
                #expect(
                    try settings.control(pane.name, role: kAXButtonRole)
                        .selected == true
                )
                try settings.expectText(pane.content)
                if pane.interaction == .settings(.openAboutSettings) {
                    let version = try #require(
                        Bundle.main.infoDictionary?[
                            "CFBundleShortVersionString"
                        ] as? String
                    )
                    try settings.expectText("Version \(version)")
                    #expect(
                        try
                            !settings.control(
                                "Check for updates…",
                                role: kAXButtonRole
                            )
                            .enabled
                    )
                }
            }
        }
    }

    @Test("Down in the list of panes chooses the pane after the chosen one")
    func anArrowKeyChoosesTheNextPane() async throws {
        try await SettingsInteractionWindow.open { settings in
            try await settings.withKeyFocus {
                try settings.click(
                    settings.control("Appearance", role: kAXButtonRole)
                )
                try await settings.settled()
                try await settings.interact(
                    .settings(.chooseSettingsPaneByArrowKey)
                ) {
                    try settings.screen.key(.downArrow)
                } check: {
                    #expect(
                        try settings.control("Library", role: kAXButtonRole)
                            .selected == true
                    )
                    let shown = try settings.nodes()
                    #expect(!shown.contains { $0.textWords == "Detail" })
                }
            }
        }
    }

    @Test("About names the version and the commit, with no update check")
    func aboutNamesTheVersionAndOffersNoUpdateCheckInADevelopmentBuild()
        async throws
    {
        // The window's updater is not started, as in a development build.
        try await SettingsInteractionWindow.open(
            .about,
            build: BuildStamp(version: "1.2.3", commit: "0a1b2c3")
        ) { settings in
            try settings.expectText("Version 1.2.3")
            try settings.expectText("0a1b2c3")
            try settings.expectText(bridgeDiscogsApiNotice())
            #expect(
                try
                    !settings.control(
                        "Check for updates…",
                        role: kAXButtonRole
                    )
                    .enabled
            )
        }
    }

    @Test("A build that leaves the commit empty names no commit")
    func aBuildThatLeavesTheCommitEmptyNamesNone() {
        let stamp = BuildStamp(
            info: ["CFBundleShortVersionString": "1.2.3", "BaeGitCommit": ""]
        )
        #expect(stamp.version == "1.2.3")
        #expect(stamp.commit == nil)
    }

    @Test("Check for updates… on About asks for an update")
    func aboutChecksForUpdatesByPress() async throws {
        var asked = 0
        try await SettingsInteractionWindow.open(
            .about,
            updates: CheckForUpdatesViewModel(
                canCheck: Just(true),
                check: { asked += 1 }
            )
        ) { settings in
            let button = try settings.control(
                "Check for updates…",
                role: kAXButtonRole
            )
            try await settings.interact(.settings(.checkSettingsForUpdates)) {
                try settings.click(button)
            } check: {
                #expect(asked == 1)
            }
        }
    }
}
