// periphery:ignore:all - baeAppTests makes the recorder, starts and stops it
// and reads what it records.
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
    /// The views report to the recorder their window's environment holds
    /// (`motionRecorder`): the test makes one, opens its window with it and
    /// has the recorder record that window.
    @MainActor
    @Observable
    final class MotionRecorder: NSObject, SCStreamOutput, SCStreamDelegate {
        @ObservationIgnored
        let folder: URL
        /// The stream of the window's pictures while it runs.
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

        // The facts below are written during a layout pass or a view's
        // body, where AppKit and SwiftUI track what is read: they are kept
        // outside the observation, which a write would otherwise tell to
        // lay the window out again, and each write says it changed them
        // without reading them.
        @ObservationIgnored
        private var storedPasses: [Pass] = []
        @ObservationIgnored
        private var storedTicks: [Tick] = []
        @ObservationIgnored
        private var storedEvents: [Announcement] = []
        @ObservationIgnored
        private var storedFrames: [Frame] = []
        @ObservationIgnored
        private var storedTitles: [String: String] = [:]
        @ObservationIgnored
        private var storedWork: [Work: Int] = [:]

        /// Work in SwiftUI that a test counts, to learn that a change of the
        /// window's size, or a scroll, reached no SwiftUI view.
        enum Work: Hashable {
            /// The main window gave its hosting views new roots.
            case windowRoots
            /// The album grid's SwiftUI view gave its AppKit view new input,
            /// as it does each time the grid's body runs.
            case gridInput
            /// An album card's body ran, as it does when the card's input
            /// changes.
            case cardBody
            /// A row of the import track table drew its body.
            case trackRowBody
            /// The body of the library heading's view name ran, as it does
            /// when what it draws changes.
            case headingBody
            /// The heading over the Library's pages got new input from
            /// SwiftUI, as it does each time the Library's body runs.
            case pageHeadingInput
            /// The person page's body ran.
            case personPageBody
            /// The body of a section's See all on a person's page ran.
            case personSeeAllBody
            /// A playlist's list of entries ran its body.
            case playlistListBody
            /// A browse list's body ran.
            case browseListBody
            /// The body of History's list of plays ran.
            case historyPlaysBody
            /// A queue lane's body ran.
            case queueSectionBody
            /// The lightbox's stage was built again, as it is when the
            /// lightbox's body runs.
            case lightboxStage
            /// The welcome screen's content was built again, as it is when
            /// the screen's body runs.
            case welcomeContent
            /// The bulk selection pane's card was built again.
            case bulkCard
            /// The sheep's SwiftUI view gave its AppKit view new input, as it
            /// does each time the sheep's body runs.
            case sheepInput
        }

        /// The layout passes of the album grid so far, in order.
        var passes: [Pass] {
            access(keyPath: \.passes)
            return storedPasses
        }

        /// The ticks of the window's clock so far, one for each callback of
        /// its display link.
        var ticks: [Tick] {
            access(keyPath: \.ticks)
            return storedTicks
        }

        /// The events the app has announced, in order.
        var events: [Announcement] {
            access(keyPath: \.events)
            return storedEvents
        }

        /// The pictures of the window written so far, in the order their
        /// files were finished.
        var frames: [Frame] {
            access(keyPath: \.frames)
            return storedFrames
        }

        /// The title of each album the grid has drawn, by album id.
        var titles: [String: String] {
            access(keyPath: \.titles)
            return storedTitles
        }

        /// Whether the stream of the window's pictures runs.
        var isRecording: Bool { stream != nil }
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
            withMutation(keyPath: \.passes) { storedPasses.append(pass) }
        }

        /// Records that a tick of the window's clock ran its followers from
        /// `began` until now, in the display link's callback for a display
        /// frame of `frame` seconds.
        func tick(began: CFTimeInterval, frame: CFTimeInterval) {
            let tick = Tick(
                began: began,
                seconds: CACurrentMediaTime() - began,
                frame: frame
            )
            withMutation(keyPath: \.ticks) { storedTicks.append(tick) }
        }

        /// Records which title an album's cards show.
        func title(_ title: String, ofAlbum albumId: String) {
            guard storedTitles[albumId] != title else { return }
            withMutation(keyPath: \.titles) { storedTitles[albumId] = title }
        }

        /// Records that the window did `work` once. A test reads the counts
        /// once the work is over, so no read observes them.
        func did(_ work: Work) {
            storedWork[work, default: 0] += 1
        }

        /// How many times the window has done `work`.
        func count(of work: Work) -> Int {
            storedWork[work] ?? 0
        }

        /// Records that the app announced `event`.
        func announce(_ event: UiTestEvent) {
            let announcement = Announcement(
                event: event,
                passes: storedPasses.count
            )
            withMutation(keyPath: \.events) {
                storedEvents.append(announcement)
            }
        }

        /// Records that the picture of the window at `time` is written to
        /// `file`.
        func addFrame(time: Double, file: URL) {
            withMutation(keyPath: \.frames) {
                storedFrames.append(Frame(time: time, file: file))
            }
        }
    }
#endif
