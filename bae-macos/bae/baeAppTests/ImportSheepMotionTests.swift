import AppKit
import BaeKit
import SwiftUI
import Testing

@testable import bae

/// The sheep on the Import screen plays in a native view that draws on its
/// own pass at each frame of its display link, so no SwiftUI view runs while
/// it plays.
@MainActor
struct ImportSheepMotionTests {
    @Test("Thirty frames of the sheep's loop run no SwiftUI update")
    func framesRunNoSwiftUI() async throws {
        let recorder = try ResizeSteps.recorder()
        let view = ImportSheep(size: 140)
            .environment(\.motionRecorder, recorder)
            // The sheep holds still, so no display link draws between steps.
            .environment(\.clockNow, Date(timeIntervalSinceReferenceDate: 0))
            .padding(20)
        try await SnapshotTestSupport.withHostedWindow(
            view,
            size: NSSize(width: 340, height: 340)
        ) { _, host in
            try await SnapshotTestSupport.settle(host)
            let sheep = try #require(Self.sheep(in: host))
            let inputs = recorder.count(of: .sheepInput)
            let drawn = sheep.drawn
            // The loop's first seconds: each frame sets the time the display
            // link would read, and draws.
            for step in 1...30 {
                sheep.show(at: Double(step) * 0.2)
                sheep.displayIfNeeded()
            }
            #expect(
                sheep.drawn - drawn == 30,
                "the sheep drew \(sheep.drawn - drawn) of 30 frames"
            )
            #expect(
                recorder.count(of: .sheepInput) == inputs,
                "SwiftUI gave the sheep's view new input \(recorder.count(of: .sheepInput) - inputs) times"
            )
        }
    }

    private static func sheep(in view: NSView) -> SheepNSView? {
        if let sheep = view as? SheepNSView { return sheep }
        for sub in view.subviews {
            if let found = sheep(in: sub) { return found }
        }
        return nil
    }
}
