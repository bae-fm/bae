import AppKit
import BaeKit
import SwiftUI
import os.log

private let albumGridMotionLogger = Logger.bae("AlbumGridMotion")

/// The animated changes of the grid's document.
extension AlbumGridDocumentView {
    /// Where the slots stood in the document before the change that
    /// `pending` records: the slots the grid had built where they stood, and
    /// every other slot of `arriving` where the old rows put it, off screen
    /// or not, so that every slot starts from a place.
    private func oldFrames(
        _ pending: AlbumGridPendingMotion,
        span: ClosedRange<CGFloat>,
        arriving: [AlbumGridRows.Slot]
    ) -> [AlbumGridCell.Identity: CGRect] {
        var from: [AlbumGridCell.Identity: CGRect] = [:]
        if let rows = pending.rows, let layout = pending.layout,
            let metrics = pending.metrics
        {
            func place(_ frame: CGRect) -> CGRect {
                documentFrame(frame, metrics: metrics, shift: pending.shift)
            }
            for slot in rows.slots(of: layout, in: span) {
                from[slot.id] = place(slot.frame)
            }
            for slot in arriving where pending.shown[slot.id] == nil {
                // The old rows hold the card at the place of its list
                // position, and only when the same album stood there.
                guard let index = layout.index(showing: slot.cell),
                    slot.cell.isDetail || layout[index].id == slot.id
                else {
                    albumGridMotionLogger.debug(
                        "The old rows hold no \(String(describing: slot.id)); it stands where the new rows put it"
                    )
                    continue
                }
                guard
                    let frame = rows.frame(
                        ofSlot: index,
                        spansRow: slot.cell.spansRow
                    )
                else {
                    preconditionFailure(
                        "the old rows hold no slot \(index) of their layout"
                    )
                }
                from[slot.id] = place(frame)
            }
        }
        for (id, frame) in pending.shown {
            from[id] = frame
        }
        return from
    }

    func documentFrame(
        _ frame: CGRect,
        metrics: AlbumGridMetrics,
        shift: CGFloat
    ) -> CGRect {
        frame.offsetBy(
            dx: LibraryContentContainer.horizontalPadding
                + metrics.leadingInset,
            dy: albumGridRingReach - shift
        )
    }

    /// Where the heading stands in this pass: at `collapse` and `inset`,
    /// where the change ends or the grid rests, or while a change runs, as
    /// far along its way there from where it stood as the cards are along
    /// theirs.
    func heading(settled collapse: CGFloat, inset: CGFloat, reached: CGFloat)
        -> AlbumGridHeadingPlace
    {
        let end = AlbumGridHeadingPlace(collapse: collapse, inset: inset)
        guard let motion else { return end }
        return motion.heading(to: end, reached: reached)
    }

    /// The farthest any of `slots` moves from where `from` puts it, in
    /// points, at least 1.
    private func farthest(
        _ slots: [AlbumGridRows.Slot],
        from: [AlbumGridCell.Identity: CGRect],
        metrics: AlbumGridMetrics,
        shift: CGFloat
    ) -> CGFloat {
        var distance: CGFloat = 1
        for slot in slots {
            guard let before = from[slot.id] else { continue }
            let to = documentFrame(slot.frame, metrics: metrics, shift: shift)
            distance = max(
                distance,
                abs(to.minX - before.minX),
                abs(to.minY - before.minY),
                abs(to.width - before.width),
                abs(to.height - before.height)
            )
        }
        return distance
    }

    /// Starts the animated change `pending` records, now that the rows have
    /// changed.
    func startMotion(
        _ pending: AlbumGridPendingMotion,
        rows: AlbumGridRows,
        input: AlbumGridInput,
        viewport: AlbumGridViewport
    ) {
        guard let placed = viewport.placed() else { return }
        let shift = placed.offset - viewport.state.offset
        let reach = placed.builtSpan.upperBound - placed.builtSpan.lowerBound
        let built = rows.slots(of: input.fit.layout, in: placed.builtSpan)
        let from = oldFrames(
            pending,
            span: (placed.builtSpan.lowerBound - reach)...(placed
                .builtSpan.upperBound + reach),
            arriving: built
        )
        let distance = farthest(
            built,
            from: from,
            metrics: input.fit.metrics,
            shift: shift
        )
        let track: SpringTrack
        switch pending.kind {
        case .pane:
            // The window sets its pane track before the layout that starts
            // this motion, and `progress` ends the motion with the track. A
            // pane that has already come to rest leaves nothing to move, and
            // replaces a motion that still runs.
            guard let paneTrack = clock.paneTrack else {
                albumGridMotionLogger.warning(
                    "The pane had come to rest before its motion of the grid's cards began; the cards take their places at once"
                )
                motion = nil
                clock.stopFollowing(self)
                viewport.endMotion()
                return
            }
            track = paneTrack
        case .own:
            let carried = motion?.pointsPerSecond(at: clock.time) ?? 0
            track = SpringTrack(
                AlbumGridMotion.Kind.detailSpring,
                from: 0,
                to: 1,
                start: clock.time,
                velocity: Double(carried / distance)
            )
        }
        motion = AlbumGridMotion(
            kind: pending.kind,
            track: track,
            from: from,
            fromShift: pending.shift,
            fromHeading: pending.heading,
            distance: distance
        )
        lateStart.begin()
        clock.follow(self) { [weak self] time in
            MainActor.assumeIsolated { self?.tick(at: time) }
        }
    }
}
