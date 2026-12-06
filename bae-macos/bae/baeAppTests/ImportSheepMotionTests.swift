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
        let recorder = try HostedResize.counter()
        let view = ImportSheep(size: 140)
            .environment(\.motionRecorder, recorder)
            .padding(20)
        try await SnapshotTestSupport.withHostedWindow(
            view,
            size: NSSize(width: 340, height: 340)
        ) { _, host in
            // Nothing waits on the playing sheep: the steps below run in one
            // turn of the main thread, where no display link frame can come
            // between them.
            host.layoutSubtreeIfNeeded()
            let sheep = try #require(Self.sheep(in: host))
            let inputs = recorder.count(of: .sheepInput)
            let picture = try #require(
                sheep.bitmapImageRepForCachingDisplay(in: sheep.bounds)
            )
            var frames: Set<Data> = []
            // The loop's first six seconds: each frame sets the time the
            // display link would read, and draws it at once.
            for step in 1...30 {
                sheep.show(at: sheep.started + Double(step) * 0.2)
                sheep.cacheDisplay(in: sheep.bounds, to: picture)
                frames.insert(try #require(picture.tiffRepresentation))
            }
            #expect(frames.count > 1, "the sheep did not move")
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
