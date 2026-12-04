#if DEBUG
    import AppKit
    import CoreMedia
    import CoreVideo
    import Observation
    import ScreenCaptureKit
    import os.log

    /// What a grid test reads of the window it drives, to judge its motion
    /// from outside the views: a picture of the window for every display frame
    /// that changes it (`frames/<number>-<time>.png` in the folder it is made
    /// with, the time in seconds on `CACurrentMediaTime`'s clock), the facts
    /// of every layout pass of the album grid, the events the app announces
    /// when a change has finished showing, and the title of each album the
    /// grid has drawn. The app reads its own window, which needs no Screen
    /// Recording permission.
    ///
    /// The views report to the recorder that is `current`: the test makes
    /// one, sets it, opens its window and has the recorder record it.
    @MainActor
    @Observable
    final class MotionRecorder: NSObject, SCStreamOutput, SCStreamDelegate {
        /// The recorder the views report to; nil records nothing.
        static var current: MotionRecorder?

        @ObservationIgnored
        let folder: URL
        @ObservationIgnored
        var window: NSWindow?
        @ObservationIgnored
        var stream: SCStream?
        @ObservationIgnored
        let output = DispatchQueue(label: "MotionRecorder.frames")
        @ObservationIgnored
        let encoder = DispatchQueue(
            label: "MotionRecorder.encode",
            attributes: .concurrent
        )
        @ObservationIgnored
        let log = Logger.bae("MotionRecorder")
        @ObservationIgnored
        nonisolated(unsafe) var number = 0

        /// The layout passes of the album grid so far, in order.
        private(set) var passes: [Pass] = []
        /// The ticks of the display link so far.
        private(set) var ticks: [Tick] = []
        /// The events the app has announced, in order.
        private(set) var events: [Announcement] = []
        /// The pictures of the window written so far, in the order their
        /// files were finished.
        var frames: [Frame] = []
        /// The title of each album the grid has drawn, by album id.
        private(set) var titles: [String: String] = [:]
        /// Whether the stream of the window's pictures runs.
        var isRecording = false
        /// Why the window is not recorded, when it is not.
        var failure: String?

        /// The view that stands where the library's heading draws its words
        /// and controls, which each pass reads the place of.
        @ObservationIgnored
        weak var heading: NSView?

        init(folder: URL) throws {
            self.folder = folder
            super.init()
            try FileManager.default.createDirectory(
                at: folder.appendingPathComponent("frames"),
                withIntermediateDirectories: true
            )
        }

        /// Starts recording `window` once it is on screen.
        func record(_ window: NSWindow) {
            self.window = window
            Task { [weak self] in
                do {
                    await Self.drawn(window)
                    try await self?.start(window)
                }
                catch {
                    self?.fail("\(error)")
                }
            }
        }

        /// Records the facts of one layout pass, with the place of the
        /// heading.
        func pass(_ pass: Pass) {
            var pass = pass
            if let heading, let window = heading.window {
                let inWindow = heading.convert(heading.bounds, to: nil)
                pass.heading = CGRect(
                    x: inWindow.minX,
                    y: window.frame.height - inWindow.maxY,
                    width: inWindow.width,
                    height: inWindow.height
                )
            }
            passes.append(pass)
        }

        /// Records that a tick of the display link laid the grid out and its
        /// slots under it from `began` until now.
        func tick(began: CFTimeInterval) {
            ticks.append(
                Tick(began: began, seconds: CACurrentMediaTime() - began)
            )
        }

        /// Records which title an album's cards show.
        func title(_ title: String, ofAlbum albumId: String) {
            guard titles[albumId] != title else { return }
            titles[albumId] = title
        }

        /// Records that the app announced `event`.
        func announce(_ event: UiTestEvent) {
            events.append(Announcement(event: event, passes: passes.count))
        }
    }
#endif
