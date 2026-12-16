import AppKit
import ApplicationServices
import FakeCore
import Testing

@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeTestSupport

extension AppearanceSettingsTabTests {
    @Test("Detail saves both choices in order after leaving Appearance")
    func detailWritesFinishInOrderAfterLeaving() async throws {
        try await SettingsInteractionWindow.open { settings in
            let line = settings.app.line
            let method = "setAlbumHeadDetail"
            let start = line.calls.all.count
            line.hold(call: method)
            let first = RecordedCall(method, "more")
            let second = RecordedCall(method, "less")

            try clickDetail("More", in: settings)
            try await Wait.until("the first Detail write to reach core") {
                line.calls.all.dropFirst(start).contains(first)
            }
            defer {
                line.handOnHeld(call: method)
                line.handOnHeld(call: method)
            }
            #expect(
                try settings.radio("More", in: "Detail")
                    .isAccessibilitySelected()
            )
            try await showPane("About", in: settings)
            try await showPane("Appearance", in: settings)
            #expect(
                try settings.radio("Less", in: "Detail")
                    .isAccessibilitySelected()
            )

            // Pick More on the reopened pane, then Less before the first
            // write can return. Less must wait for that write.
            try clickDetail("More", in: settings)
            try await Wait.untilLaidOut(settings.host) {
                try settings.radio("More", in: "Detail")
                    .isAccessibilitySelected()
            }
            try clickDetail("Less", in: settings)
            try await Wait.untilLaidOut(settings.host) {
                try settings.radio("Less", in: "Detail")
                    .isAccessibilitySelected()
            }
            try await showPane("About", in: settings)
            #expect(Array(line.calls.all.dropFirst(start)) == [first])

            try #require(line.handOnHeld(call: method))
            try await Wait.until("the second Detail write to reach core") {
                line.calls.all.dropFirst(start).contains(second)
            }
            try #require(line.handOnHeld(call: method))
            try await settings.settled()
            try await showPane("Appearance", in: settings)
            try await settings.settled()
            #expect(Array(line.calls.all.dropFirst(start)) == [first, second])
            #expect(
                try settings.radio("Less", in: "Detail")
                    .isAccessibilitySelected()
            )
        }
    }

    private func clickDetail(
        _ choice: String,
        in settings: SettingsInteractionWindow
    ) throws {
        let point = try settings.point(of: settings.radio(choice, in: "Detail"))
        try HostedInput.click(at: point, in: settings.window)
    }

    private func showPane(
        _ name: String,
        in settings: SettingsInteractionWindow
    ) async throws {
        try settings.click(settings.control(name, role: kAXButtonRole))
        try await Wait.untilLaidOut(settings.host) {
            try settings.control(name, role: kAXButtonRole).selected == true
        }
    }
}
