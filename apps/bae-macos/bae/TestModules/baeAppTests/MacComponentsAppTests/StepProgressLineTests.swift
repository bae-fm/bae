import AppKit
import BaeKit
import BaeKitStore
import BaeKitViews
import SwiftUI
import Testing

@testable import MacComponents
@testable import ShotsHarness
@testable import baeTestSupport

/// A step line keeps the room the step it shows takes when SwiftUI updates it
/// with the stream it already follows, and shows its idle content exactly
/// while its stream holds no step.
@MainActor
@Suite("Step progress line")
struct StepProgressLineTests {
    static let stoppingSync = BridgeClosingProgress(
        step: .stoppingSync,
        key: "core.library.closing_step.stopping_sync"
    )

    static let stoppingPlayback = BridgeClosingProgress(
        step: .stoppingPlayback,
        key: "core.library.closing_step.stopping_playback"
    )
    static let stoppingImports = BridgeClosingProgress(
        step: .stoppingImports,
        key: "core.library.closing_step.stopping_imports"
    )

    @Test("a running step keeps its line's height")
    func runningStepKeepsItsHeight() async throws {
        let size = NSSize(width: 360, height: 120)
        try await SnapshotTestSupport.withHostedWindow(
            MacProgressContainer(
                steps: LatestStream.closingSteps(holding: Self.stoppingSync)
                    .only
            ) {
                EmptyView()
            }
            .frame(width: size.width, height: size.height, alignment: .top),
            size: size
        ) { _, host in
            try await SnapshotTestSupport.settle(host)
            let line = try #require(
                SnapshotTestSupport.descendants(of: host)
                    .compactMap {
                        $0 as? StepProgressNSView<BridgeClosingProgress>
                    }
                    .first
            )
            #expect(line.steppingHeight > 0)
            #expect(
                abs(line.frame.height - line.steppingHeight) < 1,
                "sized \(line.frame.height) for \(line.steppingHeight)"
            )
            let words = SnapshotTestSupport.descendants(of: line)
                .compactMap { ($0 as? NSTextField)?.stringValue }
            #expect(
                words.contains { $0.hasPrefix("Stopping sync") },
                "drew \(words)"
            )
        }
    }

    @Test("a line without a bar shows the step's name alone")
    func stepWithoutBar() async throws {
        let size = NSSize(width: 360, height: 120)
        try await SnapshotTestSupport.withHostedWindow(
            MacProgressContainer(
                steps: LatestStream.closingSteps(holding: Self.stoppingSync)
                    .only,
                look: .note
            ) {
                EmptyView()
            }
            .frame(width: size.width, height: size.height, alignment: .top),
            size: size
        ) { _, host in
            try await SnapshotTestSupport.settle(host)
            let line = try #require(
                SnapshotTestSupport.descendants(of: host)
                    .compactMap {
                        $0 as? StepProgressNSView<BridgeClosingProgress>
                    }
                    .first
            )
            let bar = try #require(
                SnapshotTestSupport.descendants(of: line)
                    .compactMap { $0 as? ProgressTrackNSView }
                    .first
            )
            #expect(bar.isHidden)
            let label = try #require(
                SnapshotTestSupport.descendants(of: line)
                    .compactMap { $0 as? NSTextField }
                    .first
            )
            #expect(abs(line.frame.height - label.frame.height) < 1)
            #expect(label.stringValue.hasPrefix("Stopping sync"))
        }
    }

    @Test("a step running as the line appears shows from its first layout")
    func stepRunningAtFirstLayout() async throws {
        let size = NSSize(width: 360, height: 120)
        try await SnapshotTestSupport.withHostedWindow(
            MacProgressContainer(
                steps: LatestStream.closingSteps(holding: Self.stoppingSync)
                    .only
            ) {
                IdleMarker()
            }
            .frame(width: size.width, height: size.height, alignment: .top),
            size: size
        ) { _, host in
            // No turn of the run loop: what the line knows as it appears is
            // all the first layout has.
            host.layoutSubtreeIfNeeded()
            #expect(!Self.showsIdle(host))
        }
    }

    @Test("a step starting or ending in the stream swaps the idle content")
    func stepStartingAndEnding() async throws {
        let size = NSSize(width: 360, height: 120)
        let steps = LatestStream<BridgeClosingProgress>.written()
        try await SnapshotTestSupport.withHostedWindow(
            MacProgressContainer(steps: steps.stream.only) {
                IdleMarker()
            }
            .frame(width: size.width, height: size.height, alignment: .top),
            size: size
        ) { _, host in
            try await SnapshotTestSupport.settle(host)
            #expect(Self.showsIdle(host))

            steps.set(Self.stoppingSync)
            try await Wait.untilLaidOut(host) { !Self.showsIdle(host) }

            steps.remove()
            try await Wait.untilLaidOut(host) { Self.showsIdle(host) }
        }
    }

    @Test("a line that follows a new step ignores the old step's later value")
    func changingTheStepKeyIgnoresALateValue() async throws {
        let size = NSSize(width: 360, height: 120)
        let steps = LatestStream<BridgeClosingProgress>.written()
        steps.set(Self.stoppingSync, for: "old")
        steps.set(Self.stoppingPlayback, for: "next")
        let counter = ViewWorkCounter()
        func line(following key: String) -> some View {
            MacProgressContainer(steps: steps.stream.source(for: key)) {
                EmptyView()
            }
            .frame(width: size.width, height: size.height, alignment: .top)
            .environment(\.viewWorkCounter, counter)
        }
        try await SnapshotTestSupport.withHostedWindow(
            line(following: "old"),
            size: size
        ) { _, host in
            try await SnapshotTestSupport.settle(host)
            host.rootView.content = line(following: "next")
            try await SnapshotTestSupport.settle(host)
            let shown = try #require(
                SnapshotTestSupport.descendants(of: host)
                    .compactMap {
                        $0 as? StepProgressNSView<BridgeClosingProgress>
                    }
                    .first
            )
            let label = try #require(
                SnapshotTestSupport.descendants(of: shown)
                    .compactMap { $0 as? NSTextField }
                    .first
            )
            #expect(label.stringValue == Self.stoppingPlayback.title)

            counter.startInteraction()
            steps.set(Self.stoppingImports, for: "old")
            try await SnapshotTestSupport.settle(host)

            #expect(label.stringValue == Self.stoppingPlayback.title)
            #expect(counter.allWork.isEmpty)
        }
    }

    private static func showsIdle(_ host: NSView) -> Bool {
        host.layoutSubtreeIfNeeded()
        return SnapshotTestSupport.descendants(of: host)
            .contains { $0 is IdleMarkerNSView }
    }
}

/// Idle content a test finds in the hosted tree.
private final class IdleMarkerNSView: NSView {}

private struct IdleMarker: NSViewRepresentable {
    func makeNSView(context _: Context) -> IdleMarkerNSView {
        IdleMarkerNSView()
    }

    func updateNSView(_: IdleMarkerNSView, context _: Context) {}
}
