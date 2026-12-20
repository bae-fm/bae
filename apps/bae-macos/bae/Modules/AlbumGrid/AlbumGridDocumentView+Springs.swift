import AppKit
import BaeKit
import BaeKitViews
import MacComponents
import SwiftUI
import os.log

let albumGridMotionLogger = Logger.bae("AlbumGridMotion")

/// The change that a layout pass starts: where the slots stood, and the
/// springs the pass adds as it places each slot where the change ends.
struct AlbumGridSpringStart {
    let old: AlbumGridPendingMotion
    /// How far the pass moves the scroll offset.
    var scrolled: CGFloat = 0
    /// Where the new rows put each slot near the span the grid builds,
    /// which a slot that leaves the view moves to.
    var ends: [AlbumGridCell.Identity: CGRect] = [:]
    var moves: [AlbumGridLayerMove] = []
    var leaving: Set<AlbumGridCell.Identity> = []

    /// Where `slot` stood when the change began, in the document as the
    /// pass leaves it; nil when the old rows held no such slot.
    func place(of slot: AlbumGridRows.Slot) throws(AlbumGridRowsMiss)
        -> CGRect?
    {
        try old.place(of: slot).map { $0.offsetBy(dx: 0, dy: scrolled) }
    }

    /// How far the change moves the row that the detail of the album
    /// `albumId` stood under: its last slot that is no filler, the slot
    /// before the fillers that end the row in the old rows, from where it
    /// stood to where the new rows put it; nil when the old rows hold no
    /// such slot, or the new rows put it out of reach. Throws when the old
    /// rows hold no frame for that slot.
    func moveOfRow(aboveDetailOf albumId: String) throws(AlbumGridRowsMiss)
        -> CGFloat?
    {
        guard let layout = old.layout, let rows = old.rows,
            let metrics = old.metrics,
            var above = layout.index(of: .detail(albumId: albumId))
        else { return nil }
        above -= 1
        while above >= 0, case .filler = layout[above] {
            above -= 1
        }
        guard above >= 0, let now = ends[layout[above].id] else { return nil }
        let was = try old.frame(
            ofSlot: above,
            of: rows,
            layout: layout,
            metrics: metrics
        )
        return now.minY - was.minY - scrolled
    }
}

extension AlbumGridDocumentView {
    /// Where `rows` put each slot near the span `placed` builds, in the
    /// document.
    func ends(
        of rows: AlbumGridRows,
        fit: AlbumGridFit,
        near placed: AlbumGridPlaced
    ) -> [AlbumGridCell.Identity: CGRect] {
        let span = placed.builtSpan
        let reach = span.upperBound - span.lowerBound
        let near = rows.slots(
            of: fit.layout,
            in: (span.lowerBound - reach)...(span.upperBound + reach)
        )
        return Dictionary(
            near.map { slot in
                (slot.id, fit.metrics.documentFrame(slot.frame))
            },
            uniquingKeysWith: { first, _ in first }
        )
    }

    /// The layers that move with `slot`'s view: the card's own layer and
    /// the layers it lays out from its width, or a hosted slot's layer.
    private func movingLayers(of slot: AlbumGridBuiltSlot) -> [CALayer] {
        switch slot {
        case .card(let card, _):
            [card.layer].compactMap(\.self) + card.motionLayers
        case .hosted(let hosted): [hosted.layer].compactMap(\.self)
        }
    }

    /// Puts `view` at `to` at the opacity `toOpacity`, and returns the
    /// springs that move `layers` there from where they stand with the view
    /// at `from` at the opacity `opacity`.
    func moves(
        of view: NSView,
        layers: [CALayer],
        from: (frame: CGRect, opacity: CGFloat),
        to: (frame: CGRect, opacity: CGFloat)
    ) -> [AlbumGridLayerMove] {
        view.frame = from.frame
        view.alphaValue = from.opacity
        let before = layers.map(AlbumGridLayerPlace.init)
        view.frame = to.frame
        view.alphaValue = to.opacity
        return zip(before, layers.map(AlbumGridLayerPlace.init))
            .flatMap { $0.moves(to: $1) }
    }

    /// Puts the slot `id`'s view at `to`, and returns the springs that move
    /// it there from `from`, with its panel's shadow for a detail.
    func springMoves(
        of slot: AlbumGridBuiltSlot,
        id: AlbumGridCell.Identity,
        from: (frame: CGRect, opacity: CGFloat),
        to: (frame: CGRect, opacity: CGFloat)
    ) -> [AlbumGridLayerMove] {
        var moves = moves(
            of: slot.view,
            layers: movingLayers(of: slot),
            from: from,
            to: to
        )
        if id.isDetail {
            let shadow = panelShadow(of: id)
            let around = StretchableShadow.panel
            moves += self.moves(
                of: shadow,
                layers: [shadow.layer].compactMap(\.self),
                from: (around.frame(around: from.frame), from.opacity),
                to: (around.frame(around: to.frame), to.opacity)
            )
        }
        return moves
    }

    /// Places the slot `slot` that the grid built, at `to`: from where it
    /// stood when the change this pass starts began, or, built while a
    /// motion runs, from where that motion's old rows put it, on that
    /// motion's springs; else at once.
    func place(
        _ built: AlbumGridBuiltSlot,
        _ slot: AlbumGridRows.Slot,
        at to: CGRect,
        isNew: Bool
    ) {
        if var start {
            let before = reportingMiss { () throws(AlbumGridRowsMiss) in
                try start.place(of: slot)
            }
            if let from = AlbumGridMotion.start(
                of: slot.id,
                before: before,
                to: to
            ) {
                start.moves += springMoves(
                    of: built,
                    id: slot.id,
                    from: from,
                    to: (to, 1)
                )
                start.leaving.remove(slot.id)
                self.start = start
                return
            }
        }
        else if isNew, let running = springs.last,
            let from = reportingMiss({ () throws(AlbumGridRowsMiss) in
                try running.place(of: slot)
            })
        {
            for move in springMoves(
                of: built,
                id: slot.id,
                from: (from, 1),
                to: (to, 1)
            ) {
                move.layer.addSpring(
                    running.spring,
                    of: move.keyPath,
                    by: move.offset,
                    begin: running.begin.time,
                    key: running.key(move.keyPath)
                )
            }
            return
        }
        built.view.frame = to
        built.view.alphaValue = 1
    }

    /// Whether the slot `id`, which the rows of this pass do not build,
    /// stays: it stood in view when the change this pass starts began, and
    /// it moves out of the view on the spring, or it leaves the view on the
    /// springs of a motion that still runs.
    func keepsLeaving(_ slot: AlbumGridBuiltSlot, id: AlbumGridCell.Identity)
        -> Bool
    {
        if springs.contains(where: { $0.leaving.contains(id) }) {
            return true
        }
        guard var start else { return false }
        guard let before = start.old.shown[id],
            before.maxY > start.old.shownSpan.lowerBound,
            before.minY < start.old.shownSpan.upperBound
        else {
            albumGridMotionLogger.debug(
                "\(String(describing: id)) leaves at once: it stood at \(String(describing: start.old.shown[id])), out of the shown \(String(describing: start.old.shownSpan))"
            )
            return false
        }
        let from = before.offsetBy(dx: 0, dy: start.scrolled)
        let end: (frame: CGRect, opacity: CGFloat)
        if let place = start.ends[id] {
            end = (place, 1)
        }
        else if case .detail(let albumId) = id {
            // A detail that closes closes where it stood, under the row it
            // opened under, which may move.
            end = (
                AlbumGridMotion.collapsed(from)
                    .offsetBy(
                        dx: 0,
                        dy: reportingMiss { () throws(AlbumGridRowsMiss) in
                            try start.moveOfRow(aboveDetailOf: albumId)
                        } ?? 0
                    ),
                0
            )
        }
        else {
            albumGridMotionLogger.debug(
                "\(String(describing: id)) leaves at once: the rows hold it no more"
            )
            return false
        }
        albumGridMotionLogger.debug(
            "\(String(describing: id)) leaves on the spring from \(String(describing: from)) to \(String(describing: end.frame))"
        )
        start.moves += springMoves(of: slot, id: id, from: (from, 1), to: end)
        start.leaving.insert(id)
        self.start = start
        return true
    }

    /// Adds the springs of the change this pass started, with the heading's
    /// and the scroll view's from `edges`, as they stood before the pass,
    /// all beginning now (the side pane's, at the commit), in one transaction whose completion ends the
    /// motion.
    func startSprings(
        _ start: AlbumGridSpringStart,
        edges: [AlbumGridLayerPlace]
    ) {
        // The side pane's toggle begins its springs with the pane's, when
        // Core Animation commits the window's layout of the toggle. The
        // grid reads the time from its own layer, so that a difference from
        // the pane's time shows.
        let begin: SpringBegin
        switch start.old.kind {
        case .own:
            begin = SpringBegin(at: CACurrentMediaTime())
        case .pane:
            begin = SpringBegin()
        }
        let motion = AlbumGridSpringMotion(
            id: nextSpringId,
            spring: start.old.kind.spring,
            begin: begin,
            old: start.old,
            scrolled: start.scrolled,
            leaving: start.leaving
        )
        nextSpringId += 1
        springs.append(motion)
        let moves =
            start.moves
            + edges.flatMap { $0.moves(to: AlbumGridLayerPlace($0.layer)) }
        albumGridMotionLogger.debug(
            "motion \(motion.id) begins with \(moves.count) springs, \(motion.leaving.count) slots leaving"
        )
        commitCountedTransaction {
            for move in moves {
                move.layer.addSpring(
                    motion.spring,
                    of: move.keyPath,
                    by: move.offset,
                    begin: motion.begin.time,
                    key: motion.key(move.keyPath)
                )
            }
        } completion: { [weak self] in
            self?.springsEnded(motion.id)
        }
        if case .pane = start.old.kind, let first = moves.first {
            let key = motion.key(first.keyPath)
            SidePaneMotion.resolve(begin, from: first.layer, key: key) {
                [weak self] time in
                if time == nil {
                    self?
                        .reportBug(
                            operation: "read when the grid's springs began",
                            detail: "a moved layer has no spring \(key)"
                        )
                }
            }
        }
    }

    /// The place `lookup` finds in the old rows, or nil when they hold
    /// none; a layout and rows that disagree are a bug of the grid's, which
    /// it reports, and the slot then moves from no old place.
    func reportingMiss<Place>(
        _ lookup: () throws(AlbumGridRowsMiss) -> Place?
    ) -> Place? {
        do {
            return try lookup()
        }
        catch {
            reportBug(
                operation: "place a slot where it stood",
                detail: "\(error)"
            )
            return nil
        }
    }

    /// Logs and reports a bug in the grid's own bookkeeping, and goes on.
    @discardableResult
    func reportBug(operation: String, detail: String) -> BridgeError {
        albumGridMotionLogger.reportBug(
            operation: operation,
            detail: detail,
            to: bugReporter
        )
    }

    /// The springs of the motion `id` have ended: the slots that left the
    /// view with it, and that no motion still moves, go.
    private func springsEnded(_ id: Int) {
        guard let index = springs.firstIndex(where: { $0.id == id }) else {
            reportBug(
                operation: "end a motion of the grid",
                detail: "the grid runs no motion \(id)"
            )
            return
        }
        let ended = springs.remove(at: index)
        if let began = ended.begin.time {
            albumGridMotionLogger.debug(
                "motion \(id) ends \(Int((CACurrentMediaTime() - began) * 1000)) ms after it began"
            )
        }
        else {
            albumGridMotionLogger.debug("motion \(id) ends with no begin time")
        }
        for leaving in ended.leaving
        where !builtIds.contains(leaving)
            && !springs.contains(where: { $0.leaving.contains(leaving) })
        {
            slots[leaving]?.remove()
            slots[leaving] = nil
        }
        placeShadow()
        hoverWherePointerIs()
        #if DEBUG
            if springs.isEmpty {
                recordPass()
            }
        #endif
    }
}
