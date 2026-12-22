import ApplicationServices
import FakeCore
import Foundation
import Testing

@testable import MacServices
@testable import ShotsHarness
@testable import baeAppHost
@testable import baeSettingsTestSupport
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
                interaction: .openAppearanceSettings
            ),
            Pane(
                name: "Playback",
                content: "Loudness",
                interaction: .openPlaybackSettings
            ),
            Pane(
                name: "Transfers",
                content: "Uploads at once",
                interaction: .openTransfersSettings
            ),
            Pane(
                name: "Import",
                content: "Identify automatically",
                interaction: .openImportSettings
            ),
            Pane(
                name: "Save as",
                content: "Formats",
                interaction: .openSaveAsSettings
            ),
            Pane(
                name: "Subsonic",
                content: "Sign-in",
                interaction: .openSubsonicSettings
            ),
            Pane(
                name: "Automation",
                content: "Status",
                interaction: .openAutomationSettings
            ),
            Pane(
                name: "About",
                content: "About",
                interaction: .openAboutSettings
            ),
        ]
    )
    func clickingAPaneShowsItsContents(_ pane: Pane) async throws {
        try await SettingsInteractionWindow.open(pane.start) { settings in
            let button = try settings.control(pane.name, role: kAXButtonRole)
            #expect(button.selected != true)
            let calls: [RecordedCall]
            switch pane.interaction {
            case .openPlaybackSettings:
                calls = [RecordedCall("startCastDiscovery", "settingsPage")]
            case .openImportSettings:
                calls = [RecordedCall("revalidateDiscogsToken")]
            case .openAutomationSettings:
                calls = [RecordedCall("getMcpServerStatus")]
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
                if pane.interaction == .openAboutSettings {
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
}
