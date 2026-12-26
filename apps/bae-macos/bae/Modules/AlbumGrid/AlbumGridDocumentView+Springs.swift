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
        // Core starts the detail. It knows a card or a heading by its place
        // alone, so the grid finds where one stood by its album or artist.
        if slot.id.isDetail { return slot.from?.inDocument(old.direction) }
        return old.place(of: slot.id, showing: slot.cell)
            .map { ($0.offsetBy(dx: 0, dy: scrolled), 1) }
    }
}

extension AlbumGridDocumentView {
    /// The layers that move with `slot`'s view: the card's own layer and
    /// the layers it lays out from its width, or a hosted slot's layers.
    private func movingLayers(of slot: AlbumGridBuiltSlot) -> [CALayer] {
        switch slot {
        case .card(let card, _):
            [card.layer].compactMap(\.self) + card.motionLayers
        case .placeholder(let placeholder):
            [placeholder.layer, placeholder.cover].compactMap(\.self)
        case .hosted(let hosted): hosted.motionLayers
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
            join(
                running,
                springMoves(
                    of: built,
                    id: slot.id,
                    from: (from, 1),
                    to: (to, 1)
                )
            )
            return
        }
        built.view.frame = to
        built.view.alphaValue = 1
    }

    /// Adds `moves`, of a slot built while the motion `running` runs, to that
    /// motion. A slot built before the motion's begin time is known begins
    /// with its own commit, and with the motion once the time is known.
    private func join(
        _ running: AlbumGridSpringMotion,
        _ moves: [AlbumGridLayerMove]
    ) {
        func add(begin: CFTimeInterval?) {
            for move in moves {
                move.layer.addSpring(
                    running.spring,
                    of: move.keyPath,
                    by: move.offset,
                    begin: begin,
                    key: running.key(move.keyPath)
                )
            }
        }
        if running.begin.time == nil { add(begin: nil) }
        running.begin.whenKnown { [weak self] time in
            // A slot built in this pass has yet to join the window's layers,
            // so the grid's layer, whose time is the slot's, converts it.
            guard let self else { return }
            guard let layer else {
                reportBug(
                    operation: "move a new slot with a running motion",
                    detail: "the grid's document has no layer"
                )
                return
            }
            add(begin: layer.convertTime(time, from: nil))
        }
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
        let from = leaves.from.inDocument(direction)
        let to = leaves.to.inDocument(direction)
        albumGridMotionLogger.debug(
            "\(String(describing: id)) leaves on the spring from \(String(describing: from.frame)) to \(String(describing: to.frame))"
        )
        if case .card(let card, _) = slot { card.finalWidth = to.frame.width }
        start.moves += springMoves(of: slot, id: id, from: from, to: to)
        start.leaving.insert(id)
        self.start = start
        return true
    }

    /// Adds the springs of the change this pass started, with the heading's
    /// and the scroll view's from `edges`, as they stood before the pass, in
    /// one transaction whose completion ends the motion. They all begin when
    /// Core Animation commits them, with the side pane's when its toggle
    /// started the change, so the first frame shows each layer where the
    /// change starts it, however long the main thread takes to commit. A
    /// change that moves no layer runs no motion.
    func startSprings(
        _ start: AlbumGridSpringStart,
        edges: [AlbumGridLayerPlace]
    ) {
        let moves =
            start.moves
            + edges.flatMap { $0.moves(to: AlbumGridLayerPlace($0.layer)) }
            + documentMoves(edges: edges)
        guard !moves.isEmpty else {
            albumGridMotionLogger.debug(
                "a change moves no layer, \(start.leaving.count) slots leaving at once"
            )
            removeLeft(start.leaving)
            return
        }
        guard let layer else {
            reportBug(
                operation: "move the grid's slots on springs",
                detail: "the grid's document has no layer"
            )
            removeLeft(start.leaving)
            return
        }
        let motion = AlbumGridSpringMotion(
            id: nextSpringId,
            spring: start.motion.spring.spring,
            begin: SpringBegin(in: layer),
            old: start.old,
            scrolled: start.scrolled,
            leaving: start.leaving
        )
        nextSpringId += 1
        springs.append(motion)
        albumGridMotionLogger.debug(
            "motion \(motion.id) starts with \(moves.count) springs, \(motion.leaving.count) slots leaving"
        )
        commitCountedTransaction {
            for move in moves {
                move.layer.addSpring(
                    motion.spring,
                    of: move.keyPath,
                    by: move.offset,
                    begin: nil,
                    key: motion.key(move.keyPath)
                )
            }
        } completion: { [weak self] in
            self?.springsEnded(motion.id)
        }
    }

    /// From right to left the document counts x from its right edge, and its
    /// layer stands at the clip view's left edge, which springs from where it
    /// stood in `edges` as the width changes, as when the side pane opens: the
    /// spring of the document's layer by the change of width, which keeps a
    /// card that keeps its place still.
    private func documentMoves(edges: [AlbumGridLayerPlace])
        -> [AlbumGridLayerMove]
    {
        guard direction == .rightToLeft else { return [] }
        guard let layer, let clip = enclosingScrollView?.contentView.layer,
            let before = edges.first(where: { $0.layer === clip })
        else {
            reportBug(
                operation: "move the grid's document with its width",
                detail: "the document or the clip view has no layer place"
            )
            return []
        }
        let widened = before.size.width - clip.bounds.width
        guard widened != 0 else { return [] }
        return [
            AlbumGridLayerMove(
                layer: layer,
                keyPath: "position",
                offset: .point(CGPoint(x: widened, y: 0))
            )
        ]
    }

    /// Logs and reports a bug in the grid's own bookkeeping, and goes on.
    @discardableResult
    func reportBug(operation: StaticString, detail: AppBug)
        -> BridgeError
    {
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
                detail: AppBug(
                    "the grid runs no motion of an end it was told of",
                    localDetail: "motion \(id)"
                )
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
        removeLeft(ended.leaving)
        #if DEBUG
            if springs.isEmpty {
                recordPass()
            }
        #endif
    }

    /// Takes out the slots of `leaving` that the rows do not build and that
    /// no running motion moves.
    private func removeLeft(_ leaving: Set<AlbumGridCell.Identity>) {
        for id in leaving
        where !builtIds.contains(id)
            && !springs.contains(where: { $0.leaving.contains(id) })
        {
            slots[id]?.remove()
            slots[id] = nil
        }
        placeShadow()
        hoverWherePointerIs()
    }
}
