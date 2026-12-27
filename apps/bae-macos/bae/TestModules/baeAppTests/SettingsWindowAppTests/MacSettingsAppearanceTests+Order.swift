import ApplicationServices
import FakeCore
import Testing

@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeSettingsTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

extension MacSettingsAppearanceTests {
    @Test("Detail saves both choices in order after leaving Appearance")
    func detailWritesFinishInOrderAfterLeaving() async throws {
        try await SettingsInteractionWindow.open { settings in
            let line = settings.app.line
            let method = "setAlbumHeadDetail"
            let first = RecordedCall(method, "more")
            let second = RecordedCall(method, "less")
            let start = line.calls.all.count
            line.hold(call: method)
            defer {
                line.handOnHeld(call: method)
                line.handOnHeld(call: method)
            }

            try await chooseDetail("More", in: settings, call: first)
            try await showPane(
                "About",
                .settings(.openAboutSettings),
                in: settings
            )
            try await showPane(
                "Appearance",
                .settings(.openAppearanceSettings),
                in: settings
            )
            #expect(
                try settings.radio("Less", in: "Detail")
                    .isAccessibilitySelected()
            )

            try await chooseDetail("More", in: settings)
            try await chooseDetail("Less", in: settings)
            try await showPane(
                "About",
                .settings(.openAboutSettings),
                in: settings
            )
            #expect(Array(line.calls.all.dropFirst(start)) == [first])

            try #require(line.handOnHeld(call: method))
            try await Wait.untilSettled(
                "the first Detail answer and the next write",
                window: settings.window,
                fake: line
            ) { line.calls.all.dropFirst(start).contains(second) }
            try #require(line.handOnHeld(call: method))
            try await settings.settled()

            try await showPane(
                "Appearance",
                .settings(.openAppearanceSettings),
                in: settings
            )
            #expect(Array(line.calls.all.dropFirst(start)) == [first, second])
            #expect(
                try settings.radio("Less", in: "Detail")
                    .isAccessibilitySelected()
            )
        }
    }

    private func chooseDetail(
        _ choice: String,
        in settings: SettingsInteractionWindow,
        call: RecordedCall? = nil
    ) async throws {
        let point = try settings.point(of: settings.radio(choice, in: "Detail"))
        try await settings.interact(
            .albumDetail(.changeAlbumDetail),
            calls: call.map { [$0] } ?? []
        ) {
            try HostedInput.click(at: point, in: settings.window)
            if let call {
                try await Wait.until("the first Detail write to reach core") {
                    settings.app.line.calls.all.contains(call)
                }
            }
        } check: { () throws in
            #expect(
                try settings.radio(choice, in: "Detail")
                    .isAccessibilitySelected()
            )
        }
    }

    private func showPane(
        _ name: String,
        _ interaction: Interaction,
        in settings: SettingsInteractionWindow
    ) async throws {
        let button = try settings.control(name, role: kAXButtonRole)
        try await settings.interact(interaction) {
            try settings.click(button)
        } check: { () throws in
            #expect(
                try settings.control(name, role: kAXButtonRole).selected == true
            )
        }
    }
}
