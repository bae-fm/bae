import AppKit
import BaeKit
import BaeKitViews
import MacComponents
import SwiftUI
import os.log

let albumGridMotionLogger = Logger.bae("AlbumGridMotion")

/// The change that a layout pass starts: where the slots stood, the motion
/// core gives it, and the springs the pass adds as it places each slot where
/// the change ends.
struct AlbumGridSpringStart {
    let old: AlbumGridPendingMotion
    /// The rows `old` had drawn, which the motion starts from.
    let drawn: AlbumGridDrawn
    let motion: BridgeAlbumGridMotion
    /// Where each slot of the old rows that the change takes out of them
    /// goes, by its name.
    let leaves: [AlbumGridCell.Identity: BridgeAlbumGridLeaving]
    var moves: [AlbumGridLayerMove] = []
    var leaving: Set<AlbumGridCell.Identity> = []

    init(
        old: AlbumGridPendingMotion,
        drawn: AlbumGridDrawn,
        motion: BridgeAlbumGridMotion
    ) {
        self.old = old
        self.drawn = drawn
        self.motion = motion
        leaves = Dictionary(
            motion.leaving.map {
                (drawn.names.id(of: drawn.names.cell($0.cell)), $0)
            },
            uniquingKeysWith: { first, _ in first }
        )
    }

    /// How far the pass moves the scroll offset.
    var scrolled: CGFloat { motion.scrolled }

    /// Where `slot` starts the motion, and how opaque it is then; nil for a
    /// slot that stands where the new rows put it, such as an album that is
    /// new to the list.
    func start(of slot: AlbumGridPlacedCell)
        -> (frame: CGRect, opacity: CGFloat)?
    {
        if slot.id.isDetail { return slot.from?.inDocument }
        // A slot that stood moves from where it stood, whichever place of the
        // rows it had.
        if let shown = old.shown[slot.id] {
            return (shown.offsetBy(dx: 0, dy: scrolled), 1)
        }
        // Core starts a card or a heading where the old rows had its place,
        // which is this slot's when the same album or artist stood there.
        guard let from = slot.from,
            drawn.names.id(of: drawn.names.cell(slot.place)) == slot.id
        else { return nil }
        return from.inDocument
    }
}

extension AlbumGridDocumentView {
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
        _ slot: AlbumGridPlacedCell,
        at to: CGRect,
        isNew: Bool
    ) {
        if var start {
            if let from = start.start(of: slot) {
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
            let from = running.place(of: slot)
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
    /// stays: the change this pass starts moves it out of the view or closes
    /// it on the spring, or it leaves the view on the springs of a motion
    /// that still runs.
    func keepsLeaving(_ slot: AlbumGridBuiltSlot, id: AlbumGridCell.Identity)
        -> Bool
    {
        if springs.contains(where: { $0.leaving.contains(id) }) {
            return true
        }
        guard var start else { return false }
        guard let leaves = start.leaves[id] else {
            albumGridMotionLogger.debug(
                "\(String(describing: id)) leaves at once"
            )
            return false
        }
        let from = leaves.from.inDocument
        let to = leaves.to.inDocument
        albumGridMotionLogger.debug(
            "\(String(describing: id)) leaves on the spring from \(String(describing: from.frame)) to \(String(describing: to.frame))"
        )
        start.moves += springMoves(of: slot, id: id, from: from, to: to)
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
        switch start.motion.spring {
        case .grid:
            begin = SpringBegin(at: CACurrentMediaTime())
        case .pane:
            begin = SpringBegin()
        }
        let motion = AlbumGridSpringMotion(
            id: nextSpringId,
            spring: start.motion.spring.spring,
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
        if case .pane = start.motion.spring, let first = moves.first {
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
