// periphery:ignore:all - baeAppTests makes the recorder, starts and stops it
// and reads what it records.

import BaeKitViews

#if DEBUG
    import AppKit
    import BaeKit
    import CoreMedia
    import CoreVideo
    import Observation
    import ScreenCaptureKit
    import os.log

    /// What a grid test reads of the window it drives, to judge its motion
    /// from outside the views: the window's newest picture, and in a stretch
    /// that the test begins and ends (`beginStretch()`), a picture for every
    /// display frame that changes the window; the facts of every layout pass
    /// of the album grid, a sample of what the screen shows of the grid at
    /// every display frame, the events the app announces when a change has
    /// finished showing, and the title of each album the grid has drawn. The
    /// recorder keeps all of it in memory. Times are in seconds on
    /// `CACurrentMediaTime`'s clock. The app reads its own window, which
    /// needs no Screen Recording permission.
    ///
    /// The views report to the recorder their window's environment holds
    /// (`motionRecorder`): the test makes one, opens its window with it and
    /// has the recorder record that window.
    @MainActor
    @Observable
    public final class MotionRecorder: NSObject, SCStreamOutput,
        SCStreamDelegate
    {
        /// The stream of the window's pictures while it runs.
        var stream: SCStream?
        @ObservationIgnored
        let output = DispatchQueue(label: "MotionRecorder.frames")
        @ObservationIgnored
        let log = Logger.bae("MotionRecorder")

        // The facts below are written during a layout pass or a view's
        // body, where AppKit and SwiftUI track what is read: they are kept
        // outside the observation, which a write would otherwise tell to
        // lay the window out again, and each write says it changed them
        // without reading them.
        @ObservationIgnored
        private var storedPasses: [Pass] = []
        @ObservationIgnored
        private var storedSamples: [Sample] = []
        @ObservationIgnored
        private var storedSampleCall: SampleCall?
        @ObservationIgnored
        private var storedTicks: [Tick] = []
        @ObservationIgnored
        private var storedPaneBegins: [CFTimeInterval] = []
        @ObservationIgnored
        private var storedPaneSteps: [PaneStep] = []
        @ObservationIgnored
        private var storedFillSlides: [FillSlide] = []
        @ObservationIgnored
        private var storedFillSettles: [CGFloat] = []
        @ObservationIgnored
        private var storedFillReports = 0
        @ObservationIgnored
        private var storedEvents: [Announcement] = []
        @ObservationIgnored
        private var pictures = Pictures.newest(nil)
        @ObservationIgnored
        private var storedTitles: [String: String] = [:]
        @ObservationIgnored
        private var storedWork: [Work: Int] = [:]
        /// The counter of the SwiftUI work of the window's views, which the
        /// window's environment gives them with the recorder
        /// (`motionRecorder(_:)`).
        @ObservationIgnored
        public let viewWork = ViewWorkCounter()

        /// Work of the window, other than a SwiftUI view's own (`viewWork`),
        /// that a test counts: SwiftUI's input to the window's AppKit views,
        /// and the grid's updates of its album tiles.
        public enum Work: Hashable {
            /// The main window gave its hosting views new roots.
            case windowRoots
            /// The album grid's SwiftUI view gave its AppKit view new input,
            /// as it does each time the grid's body runs.
            case gridInput
            /// An album tile of the grid took new content: a tile the grid
            /// built, or one whose album's row or open state changed.
            case cardContent
            /// An album tile of the grid entered or left the selection, which
            /// shows or hides its tint.
            case cardTint
            /// The heading over the Library's pages got new input from
            /// SwiftUI, as it does each time the Library's body runs.
            case pageHeadingInput
        }

        /// The layout passes of the album grid so far, in order.
        var passes: [Pass] {
            access(keyPath: \.passes)
            return storedPasses
        }

        /// When each of the side pane's springs began, on
        /// `CACurrentMediaTime`'s clock.
        public var paneBegins: [CFTimeInterval] {
            access(keyPath: \.paneBegins)
            return storedPaneBegins
        }

        /// What the side pane has done so far as it opened, in order.
        public var paneSteps: [PaneStep] {
            access(keyPath: \.paneSteps)
            return storedPaneSteps
        }

        /// The slides of the window's fills so far.
        var fillSlides: [FillSlide] {
            access(keyPath: \.fillSlides)
            return storedFillSlides
        }

        /// How many times an anchor has told the window where its fill
        /// stands.
        var fillReports: Int {
            access(keyPath: \.fillReports)
            return storedFillReports
        }

        /// How far the end of each slide moved each fill, in points.
        var fillSettles: [CGFloat] {
            access(keyPath: \.fillSettles)
            return storedFillSettles
        }

        /// The ticks of the window's clock so far, one for each callback of
        /// its display link.
        var ticks: [Tick] {
            access(keyPath: \.ticks)
            return storedTicks
        }

        /// The events the app has announced, in order.
        public var events: [Announcement] {
            access(keyPath: \.events)
            return storedEvents
        }

        /// The pictures of the window that the recorder keeps, oldest first.
        var frames: [Frame] {
            access(keyPath: \.frames)
            return pictures.frames
        }

        /// How many bytes the pictures of the stretch take, compressed, once
        /// they pass `Pictures.cap`; nil in a stretch within it and outside
        /// a stretch.
        var bytesPastCap: Int? {
            if case .pastCap(_, let bytes) = pictures {
                bytes
            }
            else {
                nil
            }
        }

        /// The title of each album the grid has drawn, by album id.
        public var titles: [String: String] {
            access(keyPath: \.titles)
            return storedTitles
        }

        /// Whether the stream of the window's pictures runs.
        var isRecording: Bool { stream != nil }
        /// Why the window is not recorded, when it is not.
        var failure: String?

        /// The view that stands where the library's heading in the window
        /// draws its words and controls, which each pass reads the place of.
        @ObservationIgnored
        private(set) weak var heading: NSView?

        /// How many album grids in the window take samples now: a window
        /// on another section shows none, and takes no samples.
        private(set) var samplingGrids = 0

        override public init() {
            super.init()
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

        /// Records that `heading`, the row of a library heading, came into a
        /// window or left one: the passes read the place of the heading in
        /// the window, and none once it has left.
        public func headingMoved(_ heading: NSView) {
            if heading.window != nil {
                self.heading = heading
            }
            else if self.heading === heading {
                self.heading = nil
            }
        }

        /// Records the facts of one layout pass, with the place of the
        /// heading.
        public func pass(_ pass: Pass) {
            var pass = pass
            if let heading, let window = heading.window {
                pass.heading = Self.fromTop(
                    heading.convert(heading.bounds, to: nil),
                    in: window
                )
            }
            withMutation(keyPath: \.passes) { storedPasses.append(pass) }
        }

        /// `inWindow`, a rect in `window`'s base coordinates, in points from
        /// the window's top left, as the recording gives every place.
        public static func fromTop(_ inWindow: CGRect, in window: NSWindow)
            -> CGRect
        {
            CGRect(
                x: inWindow.minX,
                y: window.frame.height - inWindow.maxY,
                width: inWindow.width,
                height: inWindow.height
            )
        }

        /// A view whose layer, or whose window's content, the recording
        /// cannot place on screen.
        public struct Unplaced: Error, CustomStringConvertible {
            let what: String

            public init(
                what: String
            ) {
                self.what = what
            }

            public var description: String { what }
        }

        /// Where the screen draws `view` now, in points from the window's top
        /// left: its layer's presentation bounds, converted through each
        /// presentation above it up to the window's content layer. Nil for
        /// no view, a view in no window, and a view that the window has not
        /// displayed yet, which has no layer or no presentation and is not
        /// on screen.
        public static func shown(_ view: NSView?) throws -> CGRect? {
            guard let view, let window = view.window else { return nil }
            guard let content = window.contentView else {
                throw Unplaced(what: "the window has no content view")
            }
            // AppKit gives a view of a layer-backed window its layer when it
            // first displays the view, so a view with no layer yet, as a
            // grid just put in the window has, is not on screen.
            guard let contentLayer = content.layer,
                let layer = view.layer,
                var at = layer.presentation()
            else { return nil }
            var rect = at.bounds
            while at.model() !== contentLayer {
                guard let above = at.superlayer else {
                    throw Unplaced(
                        what:
                            "the presentation of \(view)'s layer lies under no window content layer"
                    )
                }
                rect = at.convert(rect, to: above)
                at = above
            }
            return fromTop(content.convert(rect, to: nil), in: window)
        }

        /// Records that a tick of the window's clock ran its followers from
        /// `began` until now, in the display link's callback for a display
        /// frame of `frame` seconds.
        public func tick(began: CFTimeInterval, frame: CFTimeInterval) {
            let tick = Tick(
                began: began,
                seconds: CACurrentMediaTime() - began,
                frame: frame
            )
            withMutation(keyPath: \.ticks) { storedTicks.append(tick) }
        }

        /// Records that `count` fills slid on springs that began at `begin`.
        public func fillsSlid(count: Int, begin: SpringBegin) {
            withMutation(keyPath: \.fillSlides) {
                storedFillSlides.append(FillSlide(count: count, begin: begin))
            }
        }

        /// Records that an anchor told the window where its fill stands.
        public func fillReported() {
            withMutation(keyPath: \.fillReports) { storedFillReports += 1 }
        }

        /// Records how far the end of a slide moved a fill.
        public func fillSettled(moved: CGFloat) {
            withMutation(keyPath: \.fillSettles) {
                storedFillSettles.append(moved)
            }
        }

        /// Records that a side pane spring began at `time`.
        public func paneBegan(at time: CFTimeInterval) {
            withMutation(keyPath: \.paneBegins) {
                storedPaneBegins.append(time)
            }
        }

        /// Records that the side pane did `step`.
        public func pane(_ step: PaneStep) {
            withMutation(keyPath: \.paneSteps) { storedPaneSteps.append(step) }
        }

        /// Records which title an album's cards show.
        public func title(_ title: String, ofAlbum albumId: String) {
            guard storedTitles[albumId] != title else { return }
            withMutation(keyPath: \.titles) { storedTitles[albumId] = title }
        }

        /// Records that the window did `work` once. A test reads the counts
        /// once the work is over, so no read observes them.
        public func did(_ work: Work) {
            storedWork[work, default: 0] += 1
        }

        /// How many times the window has done `work`.
        public func count(of work: Work) -> Int {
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

        /// Records `frame`, the window's newest picture.
        func addFrame(_ frame: Frame) {
            withMutation(keyPath: \.frames) { pictures.add(frame) }
        }

        /// Keeps each picture of the window from now on, beside the newest
        /// one so far, until `endStretch()`. Throws while a stretch runs.
        func beginStretch() throws {
            try withMutation(keyPath: \.frames) {
                try pictures.beginStretch()
            }
        }

        /// Drops the stretch's pictures but the newest.
        func endStretch() {
            withMutation(keyPath: \.frames) { pictures.endStretch() }
        }
    }

    /// What the recorder keeps of the grid's sampling.
    extension MotionRecorder {
        /// The samples of the grid so far, one for each display frame while
        /// the window shows a grid.
        var samples: [Sample] {
            access(keyPath: \.samples)
            return storedSamples
        }

        /// The last call of a grid's sampling display link; nil until one
        /// calls.
        var lastSampleCall: SampleCall? {
            access(keyPath: \.lastSampleCall)
            return storedSampleCall
        }

        /// A grid in the window starts or stops taking samples.
        public func gridSamples(_ sampling: Bool) {
            samplingGrids += sampling ? 1 : -1
        }

        /// Records what a call of a grid's sampling display link read at a
        /// display frame: a sample of the grid, or why there is none.
        public func sampled(_ read: Result<Sample, NoSample>) {
            let missing: NoSample?
            switch read {
            case .success(let sample): missing = keep(sample)
            case .failure(let reason): missing = reason
            }
            withMutation(keyPath: \.lastSampleCall) {
                storedSampleCall = SampleCall(
                    time: CACurrentMediaTime(),
                    missing: missing
                )
            }
        }

        /// Keeps `sample` with the place at which the screen draws the
        /// heading. When that place cannot be read, fails the recording and
        /// returns why the sample is not kept.
        private func keep(_ sample: Sample) -> NoSample? {
            var sample = sample
            do {
                sample.heading = try Self.shown(heading)
            }
            catch {
                fail("the heading's place cannot be read: \(error)")
                return .unreadable
            }
            withMutation(keyPath: \.samples) { storedSamples.append(sample) }
            return nil
        }
    }
#endif
