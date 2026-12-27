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
    private let table: NSTableView
    private var moving: [QueueMovingRow] = []
    private var nextId = 0

    init(table: NSTableView) {
        self.table = table
    }

    /// Starts the springs of `motion` on the table, which shows the rows after
    /// the change and is scrolled to `offset`. `leaving` pictures the rows of
    /// `motion.leaving`, in their order. The row at `dropped` shows over the
    /// others until it is in its place.
    func start(
        _ motion: BridgeQueueMotion,
        leaving: [QueueRowPicture],
        offset: CGFloat,
        dropped: Int?,
        bugReporter: BugReports?
    ) {
        guard let host = table.layer else {
            logger.reportBug(
                operation: "move the queue's rows",
                detail: "the queue's table has no layer",
                to: bugReporter
            )
            return
        }
        let spring = QueueSpringMotion(
            id: nextId,
            spring: motion.spring.spring,
            begin: SpringBegin(in: host)
        )
        nextId += 1
        var started: [QueueMovingRow] = []
        for (row, picture) in zip(motion.leaving, leaving) {
            picture.frame.origin.y = offset + row.to
            picture.alphaValue = row.opacityTo
            table.addSubview(picture)
            picture.layer?.zPosition = QueueDepth.picture
            started.append(
                QueueMovingRow(
                    .picture(picture),
                    QueueRowSpring(
                        motion: spring,
                        below: row.from - row.to,
                        fade: 1 - row.opacityTo
                    )
                )
            )
        }
        for row in motion.starts {
            started.append(
                QueueMovingRow(
                    .view(Int(row.index)),
                    QueueRowSpring(
                        motion: spring,
                        below: row.below,
                        fade: row.opacity - 1
                    )
                )
            )
        }
        for row in started {
            row.dropped = dropped != nil && row.index == dropped
        }
        moving += started
        commit(spring) {
            for row in started {
                guard let layer = layer(showing: row) else { continue }
                row.layer = layer
                lift(row)
                for part in row.springs {
                    add(part, to: layer, begin: nil)
                }
            }
        }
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
        for row in moving where row.index == index {
            rowView.wantsLayer = true
            run(row, on: rowView.layer)
        }
    }

    /// The table took `rowView` from its row.
    func removed(_ rowView: NSTableRowView) {
        for row in moving where row.layer != nil && row.layer === rowView.layer
        {
            run(row, on: nil)
        }
    }

    /// The layer that shows `row` now, nil while the table has no view for it.
    private func layer(showing row: QueueMovingRow) -> CALayer? {
        let view: NSView? =
            switch row.shown {
            case .view(let index):
                table.rowView(atRow: index, makeIfNecessary: false)
            case .picture(let picture): picture
            }
        // AppKit gives a view its layer when it first displays it, and a row
        // the change brought has not been displayed.
        view?.wantsLayer = true
        return view?.layer
    }

    /// Has `layer` run the springs of `row`, at the times they began, and the
    /// layer that ran them none.
    private func run(_ row: QueueMovingRow, on layer: CALayer?) {
        guard row.layer !== layer else { return }
        if let old = row.layer {
            for part in row.springs {
                for keyPath in QueueRowSpring.keyPaths {
                    old.removeAnimation(forKey: part.motion.key(keyPath))
                }
            }
            old.zPosition = 0
        }
        row.layer = layer
        guard let layer else { return }
        lift(row)
        for part in row.springs {
            part.motion.begin.join { [weak self, weak row, weak layer] time in
                // The row may have gone to another layer, or its motion ended,
                // before Core Animation told the time.
                guard let self, let row, let layer, row.layer === layer,
                    row.springs.contains(where: { $0.motion === part.motion }),
                    let host = table.layer
                else { return }
                commit(part.motion) {
                    add(
                        part,
                        to: layer,
                        begin: time.map { host.convertTime($0, from: nil) }
                    )
                }
            }
        }
    }

    private func lift(_ row: QueueMovingRow) {
        if row.dropped { row.layer?.zPosition = QueueDepth.dropped }
    }

    private func add(
        _ part: QueueRowSpring,
        to layer: CALayer,
        begin: CFTimeInterval?
    ) {
        for (keyPath, offset) in zip(
            QueueRowSpring.keyPaths,
            [part.below, part.fade]
        ) {
            layer.addSpring(
                part.motion.spring,
                of: keyPath,
                by: .number(offset),
                begin: begin,
                key: part.motion.key(keyPath)
            )
        }
    }

    /// Adds springs of `motion` to layers in one transaction, which counts for
    /// the motion until it completes.
    private func commit(_ motion: QueueSpringMotion, _ adds: () -> Void) {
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

/// One change's springs.
@MainActor
private final class QueueSpringMotion {
    /// Tells this motion's animations apart from every other motion's.
    let id: Int
    let spring: Spring
    let begin: SpringBegin
    /// The transactions that added its springs and have not completed.
    var transactions = 0

    init(id: Int, spring: Spring, begin: SpringBegin) {
        self.id = id
        self.spring = spring
        self.begin = begin
    }

    /// The key of this motion's animation of `keyPath`.
    func key(_ keyPath: String) -> String {
        "queue motion \(id) \(keyPath)"
    }
}

/// What one motion moves a row by.
private struct QueueRowSpring {
    /// What a row's springs move.
    static let keyPaths = ["position.y", "opacity"]

    let motion: QueueSpringMotion
    /// How far below its place the row starts.
    let below: CGFloat
    /// How much more opaque than it ends the row starts.
    let fade: CGFloat
}

/// A row on its way.
@MainActor
private final class QueueMovingRow {
    enum Shown {
        /// The row at this index of the table, which its view shows.
        case view(Int)
        /// A row that left the queue or the screen, which a picture shows.
        case picture(QueueRowPicture)
    }

    let shown: Shown
    var springs: [QueueRowSpring]
    /// Whether the row is the dropped one, which shows over the others.
    var dropped = false
    /// The layer that runs the springs.
    weak var layer: CALayer?

    init(_ shown: Shown, _ spring: QueueRowSpring) {
        self.shown = shown
        springs = [spring]
    }

    var index: Int? {
        if case .view(let index) = shown {
            index
        }
        else {
            nil
        }
    }

    var picture: QueueRowPicture? {
        if case .picture(let picture) = shown {
            picture
        }
        else {
            nil
        }
    }
}
