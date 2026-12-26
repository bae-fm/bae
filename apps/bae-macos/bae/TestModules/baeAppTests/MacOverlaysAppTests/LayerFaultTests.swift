import AppKit
import BaeKit
import FakeCore
import SwiftUI
import Testing

@testable import BaeKitViews
@testable import ShotsHarness
@testable import baeAppTestSupport
@testable import baeTestSupport

/// A layer the stack cannot show is a bug: the stack reports it, shows no
/// panel and leaves the app running.
@MainActor
@Suite("Layer faults")
struct LayerFaultTests {
    private let reporter = RecordingBugReporter()

    @Test("a layer over a view that is in no window is reported and not shown")
    func layerOverViewInNoWindow() async throws {
        let modals = ModalWindows(bugReporter: BugReports(reporter))
        try await SnapshotTestSupport.withHostedWindow(
            Color.clear,
            size: NSSize(width: 600, height: 400)
        ) { window, _ in
            let detached = NSView()
            modals.presentLayer(
                id: UUID(),
                over: window,
                placement: LayerPlacement(
                    view: detached,
                    cover: .presentingView
                ),
                model: LayerModel(
                    content: { AnyView(Color.clear) },
                    environment: EnvironmentValues().layerEnvironment,
                    look: PanelLook(
                        appearance: EnvironmentValues().hostedEnvironment
                            .appearance,
                        scheme: .dark
                    ),
                    fades: false,
                    shown: true
                )
            )
            #expect(modals.panels.isEmpty)
        }
        #expect(reporter.operations == ["show a layer"])
    }

    @Test("refreshing a layer that is not showing is reported")
    func refreshOfMissingLayer() {
        let modals = ModalWindows(bugReporter: BugReports(reporter))
        modals.refreshLayer(
            id: UUID(),
            placement: LayerPlacement(view: nil, cover: .window)
        )
        #expect(reporter.operations == ["refresh a layer"])
    }
}
