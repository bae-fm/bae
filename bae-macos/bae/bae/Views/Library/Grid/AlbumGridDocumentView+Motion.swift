import AppKit
import BaeKit
import SwiftUI
import os.log

let albumGridMotionLogger = Logger.bae("AlbumGridMotion")

/// The side pane's motion of the grid's document.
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
            for slot in rows.slots(of: layout, in: span) {
                from[slot.id] = metrics.documentFrame(
                    slot.frame,
                    shift: pending.shift
                )
            }
        }
        for slot in arriving where from[slot.id] == nil {
            guard
                let place = reportingMiss({ () throws(AlbumGridRowsMiss) in
                    try pending.place(of: slot)
                })
            else {
                albumGridMotionLogger.debug(
                    "The old rows hold no \(String(describing: slot.id)); it stands where the new rows put it"
                )
                continue
            }
            from[slot.id] = place
        }
        for (id, frame) in pending.shown {
            from[id] = frame
        }
        return from
    }

    /// Where the heading stands in this pass: at `collapse` and `inset`,
    /// where the change ends or the grid rests, or while the side pane
    /// moves, as far along its way there from where it stood as the cards
    /// are along theirs.
    func heading(settled collapse: CGFloat, inset: CGFloat, reached: CGFloat)
        -> AlbumGridHeadingPlace
    {
        let end = AlbumGridHeadingPlace(collapse: collapse, inset: inset)
        guard let motion else { return end }
        return motion.heading(to: end, reached: reached)
    }

    /// Starts the side pane's motion of the slots that `pending` records,
    /// now that the rows have changed.
    func startMotion(
        _ pending: AlbumGridPendingMotion,
        rows: AlbumGridRows,
        fit: AlbumGridFit,
        viewport: AlbumGridViewport
    ) {
        guard let placed = viewport.placed() else { return }
        let reach = placed.builtSpan.upperBound - placed.builtSpan.lowerBound
        let built = rows.slots(of: fit.layout, in: placed.builtSpan)
        let from = oldFrames(
            pending,
            span: (placed.builtSpan.lowerBound - reach)...(placed
                .builtSpan.upperBound + reach),
            arriving: built
        )
        // The window sets its pane track before the layout that starts this
        // motion, and `progress` ends the motion with the track. A pane that
        // has already come to rest leaves nothing to move, and replaces a
        // motion that still runs.
        guard let paneTrack = clock.paneTrack else {
            albumGridMotionLogger.warning(
                "The pane had come to rest before its motion of the grid's cards began; the cards take their places at once"
            )
            motion = nil
            clock.stopFollowing(self)
            viewport.paneMotionEnded()
            return
        }
        motion = AlbumGridMotion(
            track: paneTrack,
            from: from,
            fromShift: pending.shift,
            fromHeading: pending.heading
        )
        clock.follow(self) { [weak self] _ in
            MainActor.assumeIsolated { self?.tick() }
        }
    }
}

extension AlbumGridMetrics {
    /// Where the rows' `frame` stands in the grid's document, with the rows
    /// lifted by `shift`.
    func documentFrame(_ frame: CGRect, shift: CGFloat) -> CGRect {
        frame.offsetBy(
            dx: LibraryContentContainer.horizontalPadding + leadingInset,
            dy: albumGridRingReach - shift
        )
    }
}
