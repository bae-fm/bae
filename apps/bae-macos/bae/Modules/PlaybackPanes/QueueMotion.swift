import AppKit
import BaeKit
import BaeKitViews
import MacComponents
import OSLog
import SwiftUI

private let logger = Logger.bae("QueueMotion")

/// The order of the layers over the table's rows, which are at 0.
enum QueueDepth {
    static let picture: CGFloat = 1
    static let dropped: CGFloat = 2
    static let insertLine: CGFloat = 3
}

/// The queue's rows on their way. Additive springs move each from where core
/// says it starts, on the layer that shows the row now: AppKit gives a row's
/// view to other rows, so the springs belong to the row and not to a layer.
@MainActor
final class QueueMotion {
    let table: NSTableView
    var moving: [QueueMovingRow] = []
    private var nextId = 0
    /// Whether the table is changing its rows, while the indices of the rows on
    /// their way are those before the change.
    private var changing = false

    init(table: NSTableView) {
        self.table = table
    }

    /// The indices in the table of the rows on their way that the queue has.
    var indices: [Int] { moving.compactMap(\.index) }

    /// The part of the table's document that shows.
    var view: NSRect {
        guard let clip = table.enclosingScrollView?.contentView else {
            preconditionFailure("the queue's table is a scroll view's document")
        }
        return clip.bounds
    }

    /// Has `change` change the table's rows, during which nothing here reads
    /// the table's rows.
    func whileTableChanges(_ change: () -> Void) {
        changing = true
        defer { changing = false }
        change()
    }

    /// The springs of a change that starts now, on `spring`; nil, which is a
    /// bug, while the table has no layer to time them in.
    func springs(on spring: Spring, bugReporter: BugReports?)
        -> QueueSpringMotion?
    {
        guard let host = table.layer else {
            logger.reportBug(
                operation: "move the queue's rows",
                detail: "the queue's table has no layer",
                to: bugReporter
            )
            return nil
        }
        defer { nextId += 1 }
        return QueueSpringMotion(
            animation: SpringMotion(id: nextId, spring: spring, in: host),
            host: host
        )
    }

    /// Adds springs of `spring` that move each row of `distances` by its
    /// distance, on top of the springs it has.
    func start(
        _ spring: QueueSpringMotion,
        _ distances: [(QueueMovingRow, QueueRowDistance)]
    ) {
        // The springs that a row has already go with it to the layer that
        // shows it now, before it gets these.
        reattach()
        commit(spring) {
            for (row, distance) in distances {
                let part = QueueRowSpring(motion: spring, distance: distance)
                row.springs.append(part)
                guard let layer = row.layer else { continue }
                lift(row)
                add(part, to: layer, begin: nil)
            }
        }
    }

    /// The table draws `row` at `index`. When a row that left the queue still
    /// fades and is this one, the row has come back: the view at `index` shows
    /// it from now, and it goes on from where and how opaque its picture shows
    /// it. A row can come back as an unread row, whose entry arrives later.
    func drew(
        _ row: QueueTableRow,
        at index: Int,
        bugReporter: BugReports?
    ) {
        guard !changing, let name = row.name,
            let back = moving.first(where: { $0.faded?.row.name == name }),
            let picture = back.faded,
            let spring = springs(
                on: BridgeSpring.rows.spring,
                bugReporter: bugReporter
            )
        else { return }
        let distance = distance(of: picture, from: table.rect(ofRow: index))
        // A record may be on its way there already, as the unread row that the
        // entry arrived in or the row that a drop added: the row that came
        // back goes on from its picture alone, and stays the dropped one.
        moving.removeAll { other in
            guard other.index == index else { return false }
            if other.dropped { back.dropped = true }
            run(other, on: nil)
            other.picture?.removeFromSuperview()
            return true
        }
        run(back, on: nil)
        picture.removeFromSuperview()
        back.shown = .view(index)
        start(spring, [(back, distance)])
    }

    /// How far down from `place` the picture is, and how much more opaque it
    /// is than a row: a row shown at `place` starts so far from it to go on
    /// from where the picture shows it.
    func distance(of picture: QueueRowPicture, from place: NSRect)
        -> QueueRowDistance
    {
        QueueRowDistance(
            below: picture.frame.minY - place.minY,
            fade: picture.alphaValue - 1
        )
    }

    /// Ends every spring and takes out every picture: the rows are at their
    /// places.
    func end() {
        for row in moving {
            run(row, on: nil)
            row.picture?.removeFromSuperview()
        }
        moving = []
    }

    /// The table gave the row at `index` the view `rowView`.
    func added(_ rowView: NSTableRowView, at index: Int) {
        guard !changing else { return }
        for row in moving {
            guard case .view(index) = row.shown else { continue }
            rowView.wantsLayer = true
            run(row, on: rowView.layer)
        }
    }

    /// The table took `rowView` from its row.
    func removed(_ rowView: NSTableRowView) {
        guard !changing else { return }
        for row in moving where row.layer != nil && row.layer === rowView.layer
        {
            run(row, on: nil)
        }
    }

    /// The table scrolled: a row's view takes over from its picture once the
    /// row's place is on screen.
    func scrolled() {
        guard !changing else { return }
        for row in moving {
            guard case .picture(let picture, let index?) = row.shown,
                shows(table.rect(ofRow: index))
            else { continue }
            run(row, on: nil)
            picture.removeFromSuperview()
            row.shown = .view(index)
            run(row, on: layer(showing: row))
        }
    }

    /// Whether `place`, a row's, is on screen.
    func shows(_ place: NSRect) -> Bool {
        place.intersects(view)
    }

    /// Has the layer that shows each row on its way now run its springs.
    func reattach() {
        let layers = moving.map { layer(showing: $0) }
        // Each layer that shows another row now gives its springs up first:
        // AppKit reuses a row's view, and a motion's animations have the same
        // keys on each layer.
        for (row, layer) in zip(moving, layers) where row.layer !== layer {
            run(row, on: nil)
        }
        for (row, layer) in zip(moving, layers) { run(row, on: layer) }
    }

    /// The layer that shows `row` now, nil while the table has no view for it.
    private func layer(showing row: QueueMovingRow) -> CALayer? {
        let view: NSView? =
            switch row.shown {
            case .view(let index):
                table.rowView(atRow: index, makeIfNecessary: false)
            case .picture(let picture, _): picture
            }
        // AppKit gives a view its layer when it first displays it, and a row
        // the change brought has not been displayed.
        view?.wantsLayer = true
        return view?.layer
    }

    /// Has `layer` run the springs of `row`, at the times they began, and the
    /// layer that ran them none.
    func run(_ row: QueueMovingRow, on layer: CALayer?) {
        guard row.layer !== layer else { return }
        if let old = row.layer {
            for part in row.springs {
                for keyPath in QueueRowSpring.keyPaths {
                    old.removeAnimation(
                        forKey: part.motion.animation.key(keyPath)
                    )
                }
            }
            old.zPosition = 0
        }
        row.layer = layer
        guard let layer else { return }
        lift(row)
        for part in row.springs {
            part.motion.animation.begin.join {
                [weak self, weak row, weak layer] time in
                guard let self, let row, let layer, row.layer === layer,
                    row.springs.contains(where: { $0.motion === part.motion })
                else {
                    let id = part.motion.animation.id
                    logger.debug(
                        "a row left its layer or motion \(id) before the motion's begin time was known"
                    )
                    return
                }
                commit(part.motion) {
                    add(
                        part,
                        to: layer,
                        begin: time.map {
                            part.motion.host.convertTime($0, from: nil)
                        }
                    )
                }
            }
        }
    }

    func lift(_ row: QueueMovingRow) {
        if row.dropped { row.layer?.zPosition = QueueDepth.dropped }
    }

    func add(
        _ part: QueueRowSpring,
        to layer: CALayer,
        begin: CFTimeInterval?
    ) {
        for (keyPath, offset) in zip(
            QueueRowSpring.keyPaths,
            [part.distance.below, part.distance.fade]
        ) {
            layer.addSpring(
                part.motion.animation.spring,
                of: keyPath,
                by: .number(offset),
                begin: begin,
                key: part.motion.animation.key(keyPath)
            )
        }
    }

    /// Adds springs of `motion` to layers in one transaction, which counts for
    /// the motion until it completes.
    func commit(_ motion: QueueSpringMotion, _ adds: () -> Void) {
        motion.transactions += 1
        commitCountedTransaction(adds) { [weak self] in
            self?.completed(motion)
        }
    }

    /// A transaction of `motion` completed. When none is left the motion has
    /// ended: its springs leave each row, and a row with none goes, with its
    /// picture.
    private func completed(_ motion: QueueSpringMotion) {
        motion.transactions -= 1
        guard motion.transactions == 0 else { return }
        for row in moving {
            row.springs.removeAll { $0.motion === motion }
        }
        moving.removeAll { row in
            guard row.springs.isEmpty else { return false }
            row.layer?.zPosition = 0
            row.picture?.removeFromSuperview()
            return true
        }
    }
}
