import AppKit
import SwiftUI
import Testing

@testable import BaeKit
@testable import BaeKitViews
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeTestSupport

/// What bae's pop-up lists when its options change while its menu is open.
@MainActor
@Suite("bae's open pop-up as its options change")
struct MacMenuChangeTests {
    @Test(
        "an open pop-up lists the options that arrive, and its body runs once for them",
        AppHost.foreground
    )
    func anOpenPopUpListsTheOptionsThatArrive() async throws {
        let sources = Sources()
        let counter = ViewWorkCounter()
        try await SnapshotTestSupport.withHostedWindow(
            SourcePopUp(sources: sources)
                .environment(BugReports.recording())
                .environment(\.viewWorkCounter, counter),
            size: NSSize(width: 300, height: 100),
            // A window that took its size from the pop-up could resize while
            // the menu is open, which closes the menu.
            sizing: []
        ) { _, host in
            try await SnapshotTestSupport.settle(host)
            let control = try #require(
                try HostedMenus.controls(in: host).first
            )
            try HostedInput.click(
                at: NSPoint(x: control.midX, y: control.midY),
                in: host
            )
            defer {
                #expect(throws: Never.self) { try HostedMenus.close() }
            }
            try await SnapshotTestSupport.settle(host)
            #expect(OpenMenu.lines()?.count == 1)

            counter.startInteraction()
            sources.listed = ["First", "Second"]
            try await SnapshotTestSupport.settle(host)

            #expect(OpenMenu.titles() == ["First", "Second"])
            #expect(try counter.bodies(of: "MacPopUpButton") == 1)
            #expect(try counter.bodies(of: "MacMenuFace") == 1)

            // The lines are the same, and what choosing one does is not.
            counter.startInteraction()
            sources.round = 2
            try await SnapshotTestSupport.settle(host)
            #expect(try counter.bodies(of: "MacPopUpButton") == 1)
            #expect(counter.bodyRuns["MacMenuFace"] == nil)
            try OpenMenu.press("Second")
            #expect(sources.chosen == ["Second in round 2"])
        }
    }

    /// The sources a pop-up offers, none until they arrive.
    @MainActor
    @Observable
    final class Sources {
        var listed: [String]?
        var round = 1
        @ObservationIgnored
        var chosen: [String] = []
    }

    private struct SourcePopUp: View {
        let sources: Sources

        @State
        private var isOpen = false

        var body: some View {
            let round = sources.round
            MacPopUpButton(
                label: Text(verbatim: "Source"),
                selection: "First",
                select: { sources.chosen.append("\($0) in round \(round)") },
                onOpenChange: { isOpen = $0 },
                listsSources: true,
                options: {
                    if isOpen, let listed = sources.listed {
                        for source in listed {
                            MacPopUpOption(verbatim: source, value: source)
                        }
                    }
                    else {
                        [MacPopUpEntry<String>.waiting]
                    }
                }
            )
        }
    }
}
