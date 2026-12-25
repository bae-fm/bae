#if DEBUG
    import AppKit
    import MacComponents

    extension AlbumGridDocumentView {
        /// Gives the test's motion recording the facts of the layout pass
        /// that just ran: the scroll offset, whether a motion runs, the
        /// running motion's spring, and each slot's frame in points from the
        /// window's top left.
        func recordPass() {
            guard let recorder, let window,
                let viewport, let scroll = enclosingScrollView
            else { return }
            func fromTop(_ inWindow: CGRect) -> CGRect {
                MotionRecorder.fromTop(inWindow, in: window)
            }
            let visible = scroll.convert(scroll.contentView.frame, to: nil)
            // What the grid keeps where it is on screen.
            var anchor = ""
            switch viewport.state.anchor?.shows {
            case .album(let albumId, _, _): anchor = "album \(albumId)"
            case .detail: anchor = "detail"
            case .placeholder, nil: break
            }
            recorder.pass(
                MotionRecorder.Pass(
                    facts: MotionRecorder.Facts(
                        time: CACurrentMediaTime(),
                        offset: scroll.contentView.bounds.origin.y,
                        motion: moves,
                        visible: fromTop(visible),
                        content: bounds.height,
                        heading: nil,
                        pinned: pinned.view.flatMap {
                            $0.isHidden
                                ? nil : fromTop(convert($0.frame, to: nil))
                        },
                        slots: Dictionary(
                            uniqueKeysWithValues: slots.map {
                                (
                                    "\($0.key)",
                                    fromTop(
                                        convert($0.value.view.frame, to: nil)
                                    )
                                )
                            }
                        ),
                        opacities: Dictionary(
                            uniqueKeysWithValues: slots.map {
                                ("\($0.key)", Double($0.value.view.alphaValue))
                            }
                        ),
                        stack: stackNames(),
                        albums: albumNames(),
                        openDetail: openDetailSlot.map { "\($0)" }
                    ),
                    spring: passSpring(),
                    anchor: anchor,
                    contentHeights: Dictionary(
                        uniqueKeysWithValues: slots.compactMap { id, slot in
                            guard id.isDetail, let detail = slot.hosted else {
                                return nil
                            }
                            return ("\(id)", Double(detail.contentHeight))
                        }
                    )
                )
            )
        }

        /// The album's id of each card, by the name of its slot.
        private func albumNames() -> [String: String] {
            Dictionary(
                uniqueKeysWithValues: slots.compactMap { id, slot in
                    guard case .card(_, let albumId) = slot else { return nil }
                    return ("\(id)", albumId)
                }
            )
        }

        /// Whether a motion runs: a change whose springs run.
        private var moves: Bool { !springs.isEmpty }

        /// The running motion's spring: the latest one the grid runs.
        private func passSpring() -> MotionRecorder.PassSpring? {
            springs.last.map {
                MotionRecorder.PassSpring(begin: $0.begin, spring: $0.spring)
            }
        }

        private func stackNames() -> [String] {
            subviews.compactMap(name(of:))
        }

        /// The name a recording gives `view`: its slot's, or "shadow <slot>"
        /// for a panel's shadow; nil for any other view.
        private func name(of view: NSView) -> String? {
            if let slot = slots.first(where: { $0.value.view === view }) {
                return "\(slot.key)"
            }
            if let shadow = panelShadows.first(where: { $0.value === view }) {
                return "shadow \(shadow.key)"
            }
            if view === pinned.view {
                return "pinned heading"
            }
            return nil
        }

        /// Samples the grid for the recorder at each display frame while
        /// the grid is in a window and has a recorder, and tells the
        /// recorder, and `previous`, the recorder it had, when that starts
        /// and stops.
        func sampleWhileShown(after previous: MotionRecorder?) {
            if let sampler {
                sampler.invalidate()
                self.sampler = nil
                previous?.gridSamples(false)
            }
            sampleClock?.remove()
            sampleClock = nil
            guard let recorder, window != nil else { return }
            let link = displayLink(
                target: SampleTarget(self),
                selector: #selector(SampleTarget.frame)
            )
            link.add(to: .main, forMode: .common)
            sampler = link
            recorder.gridSamples(true)
        }

        /// What the sampling display link calls, which leaves the grid to
        /// its owner: the link keeps its target.
        @MainActor
        private final class SampleTarget: NSObject {
            weak var grid: AlbumGridDocumentView?

            init(_ grid: AlbumGridDocumentView) {
                self.grid = grid
            }

            @objc
            func frame(_: CADisplayLink) {
                grid?.reportSample()
            }
        }

        /// Gives the recorder a sample of what the screen shows of the grid
        /// now; a sample that cannot be read fails the recording.
        private func reportSample() {
            guard let recorder else { return }
            do {
                if let sample = try sample() { recorder.sample(sample) }
            }
            catch {
                recorder.fail("a sample of the grid cannot be read: \(error)")
            }
        }

        /// What the screen shows of the grid now, read from the presentation
        /// layers (`MotionRecorder.shown`): each slot's frame and opacity,
        /// the visible area, the offset and the stack, as the window last
        /// committed them, with any animation's value at the time Core
        /// Animation reads them at (`AlbumGridSampleClock`), which is the
        /// sample's time. A view that the window has not displayed yet is not
        /// on screen, and such a slot is not in the sample. Nil until the
        /// window has displayed the scroll view and the document, and has
        /// committed the clock, and while Core Animation has not started a
        /// motion's springs: until then the presentation layers run them
        /// from their commit, and the screen shows none of it. Throws for a
        /// grid that no sample can place on screen.
        private func sample() throws -> MotionRecorder.Sample? {
            guard springs.allSatisfy({ $0.begin.time != nil }) else {
                return nil
            }
            guard let scroll = enclosingScrollView else {
                throw MotionRecorder.Unplaced(
                    what: "the album grid is in no scroll view"
                )
            }
            guard let visible = try MotionRecorder.shown(scroll.contentView),
                let document = try MotionRecorder.shown(self),
                let layer
            else { return nil }
            let clock: AlbumGridSampleClock
            if let kept = sampleClock, kept.isIn(layer) {
                clock = kept
            }
            else {
                sampleClock?.remove()
                clock = AlbumGridSampleClock(in: layer)
                sampleClock = clock
            }
            guard let time = clock.time() else { return nil }
            // A layer with no sublayers, as an empty grid's, has none listed.
            let stacked = layer.presentation()?.sublayers ?? []
            let (frames, opacities) = try shownSlots()
            let stack = stacked.compactMap { sublayer in
                subviews.first { $0.layer === sublayer.model() }
                    .flatMap(name(of:))
            }
            let facts = MotionRecorder.Facts(
                time: time,
                offset: visible.minY - document.minY,
                motion: moves,
                visible: visible,
                content: document.height,
                heading: nil,
                pinned: try pinned.view.flatMap {
                    $0.isHidden ? nil : try MotionRecorder.shown($0)
                },
                slots: frames,
                opacities: opacities,
                stack: stack,
                albums: albumNames(),
                openDetail: openDetailSlot.map { "\($0)" }
            )
            return MotionRecorder.Sample(facts: facts)
        }

        /// The frame and opacity of each slot on screen, by the slot's name.
        private func shownSlots() throws
            -> (frames: [String: CGRect], opacities: [String: Double])
        {
            var frames: [String: CGRect] = [:]
            var opacities: [String: Double] = [:]
            for (id, slot) in slots {
                let view = slot.view
                // A slot makes its own layer as it is made.
                guard let slotLayer = view.layer else {
                    throw MotionRecorder.Unplaced(
                        what: "slot \(id) has no layer"
                    )
                }
                // A slot built in a pass the window has not committed yet.
                guard let shown = slotLayer.presentation(),
                    let frame = try MotionRecorder.shown(view)
                else { continue }
                // A closing detail fades out on the spring that shrinks it.
                // Past the spring's end it paints nothing, while its layer's
                // height passes below 0, which Core Animation reads back as
                // a height above 0: it has no height.
                let faded =
                    id.isDetail && id != openDetailSlot && shown.opacity <= 0
                frames["\(id)"] =
                    faded
                    ? CGRect(
                        origin: frame.origin,
                        size: CGSize(width: frame.width, height: 0)
                    )
                    : frame
                opacities["\(id)"] = Double(shown.opacity)
            }
            return (frames, opacities)
        }
    }

    /// A hidden layer whose presentation tells the time at which Core
    /// Animation evaluates the presentation layers, which can differ from
    /// `CACurrentMediaTime`: in a display link callback that ran 8 ms after
    /// its frame, behind other work of the main run loop, the presentations
    /// showed the springs as they stood 7 ms before the read. A sample
    /// stamped with the time of its read then shows the cards further back
    /// than its time, and the motion to the next sample seems to take less
    /// time than it took. The clock's position runs from 0 to `period` in
    /// each period, linearly, from when it was made, and every presentation
    /// read in the same moment shows the same time.
    @MainActor
    final class AlbumGridSampleClock {
        /// The clock's period, in seconds: longer than a turn of the main
        /// run loop can run before it reads the clock, and short enough
        /// that the position keeps a microsecond.
        private static let period: CFTimeInterval = 10
        private let layer = CALayer()
        private let start = CACurrentMediaTime()

        init(in host: CALayer) {
            layer.isHidden = true
            host.addSublayer(layer)
            let tick = CABasicAnimation(keyPath: "position.x")
            tick.fromValue = 0
            tick.toValue = Self.period
            tick.duration = Self.period
            tick.repeatCount = .infinity
            tick.beginTime = layer.convertTime(start, from: nil)
            layer.add(tick, forKey: "clock")
        }

        /// The time, on `CACurrentMediaTime`'s clock, at which Core
        /// Animation reads the presentation layers now, before or after
        /// `CACurrentMediaTime`; nil until the window has committed the
        /// clock.
        func time() -> CFTimeInterval? {
            guard let shown = layer.presentation() else { return nil }
            let now = CACurrentMediaTime()
            // How long before now the presentations are read, negative for
            // a read of a later time; less than half a period either way.
            let before = remainder(
                now - start - Double(shown.position.x),
                Self.period
            )
            return now - before
        }

        /// Whether the clock stands in `host`, the grid's layer.
        func isIn(_ host: CALayer) -> Bool {
            layer.superlayer === host
        }

        func remove() {
            layer.removeFromSuperlayer()
        }
    }
#endif
