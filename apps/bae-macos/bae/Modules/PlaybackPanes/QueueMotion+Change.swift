import AppKit
import BaeKit
import BaeKitViews
import OSLog

private let logger = Logger.bae("QueueMotion")

/// A change of the table's rows, once the table shows the rows after it.
struct QueueMotionChange {
    /// Where core's model says the rows start, and where they go.
    let motion: BridgeQueueMotion
    /// Pictures of the rows of `motion.leaving`, in their order.
    let leaving: [QueueRowPicture]
    /// The index after the change of each row on its way or leaving that the
    /// queue still has, by its index before.
    let now: [Int: Int]
    /// The rows that the table shows.
    let rows: [QueueTableRow]
    /// How far the table was scrolled before the change.
    let offsetBefore: CGFloat
    /// The index of the dropped row, which shows over the others.
    let dropped: Int?
}

extension QueueMotion {
    /// Takes the rows on their way to where the table has them after `change`,
    /// and starts the change's springs. A row still moving gets the change's
    /// distance on top of its springs, so it goes on from where it is.
    func move(_ change: QueueMotionChange, bugReporter: BugReports?) {
        guard let host = table.layer else {
            logger.reportBug(
                operation: "move the queue's rows",
                detail: "the queue's table has no layer",
                to: bugReporter
            )
            return
        }
        let spring = springs(of: change.motion, in: host)
        let distances = place(change)
        if let dropped = change.dropped {
            for row in moving where row.index == dropped { row.dropped = true }
        }
        // The springs that a row has already go with it to the layer that
        // shows it now, before it gets the change's.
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

    /// Puts each row on its way, those that the change starts among them, where
    /// the table has it now, and gives how far the change moves each.
    private func place(
        _ change: QueueMotionChange
    ) -> [(QueueMovingRow, QueueRowDistance)] {
        let starts = Dictionary(
            uniqueKeysWithValues: change.motion.starts.map {
                (
                    Int($0.index),
                    QueueRowDistance(below: $0.below, fade: $0.opacity - 1)
                )
            }
        )
        // The rows that leave, by their index before the change.
        var leaving = Dictionary(
            uniqueKeysWithValues: zip(change.motion.leaving, change.leaving)
                .map { (Int($0.index), (row: $0, picture: $1)) }
        )
        // The rows that left the queue before the change and still fade.
        let faded = moving.filter { $0.index == nil }
        // A row that left the queue off screen goes with its springs.
        moving.removeAll { row in
            guard case .view(let index) = row.shown,
                change.now[index] == nil, leaving[index] == nil
            else { return false }
            run(row, on: nil)
            return true
        }
        var distances: [(QueueMovingRow, QueueRowDistance)] = []
        for row in moving where row.index != nil {
            if let index = row.index,
                case .view = row.shown,
                let leaves = leaving.removeValue(forKey: index)
            {
                // It goes off screen or leaves the queue, so a picture takes
                // it over.
                run(row, on: nil)
                put(leaves.picture, as: leaves.row)
                row.shown = .picture(leaves.picture, index: change.now[index])
                distances.append((row, distance(of: leaves.row)))
            }
            else if let distance = follow(row, change, starts: starts) {
                distances.append((row, distance))
            }
        }
        var taken = Set(moving.compactMap(\.index))
        for row in faded {
            if let distance = bringBack(row, change, taken: &taken) {
                distances.append((row, distance))
            }
        }
        for (index, start) in starts where !taken.contains(index) {
            let row = QueueMovingRow(.view(index))
            distances.append((row, start))
            moving.append(row)
        }
        for (index, leaves) in leaving {
            put(leaves.picture, as: leaves.row)
            let row = QueueMovingRow(
                .picture(leaves.picture, index: change.now[index])
            )
            distances.append((row, distance(of: leaves.row)))
            moving.append(row)
        }
        return distances
    }

    /// Takes `row`, which stays on screen or off it, or left the queue while
    /// off screen, to where the table has it now, and gives how far the change
    /// moves it. `starts` is how far it moves each row on screen, by its index
    /// after the change.
    private func follow(
        _ row: QueueMovingRow,
        _ change: QueueMotionChange,
        starts: [Int: QueueRowDistance]
    ) -> QueueRowDistance? {
        switch row.shown {
        case .view(let index):
            guard let now = change.now[index] else {
                preconditionFailure("a row gone off screen is taken out first")
            }
            row.shown = .view(now)
            return starts[now]
        case .picture(let picture, let index?):
            if let now = change.now[index] {
                return bring(row, picture, to: now, change)
            }
            // It left the queue on its way off screen: it fades where it is.
            scroll(picture, with: change)
            let fade = picture.alphaValue
            picture.alphaValue = 0
            row.shown = .picture(picture, index: nil)
            return QueueRowDistance(below: 0, fade: fade)
        case .picture(_, nil):
            preconditionFailure("a row that fades has no place to follow to")
        }
    }

    /// Takes `row`, which fades as a row that left the queue, back to the table
    /// when the change brought it back to an index not in `taken`: it goes on
    /// from where it shows. Gives how far that moves it, nil while it goes on
    /// fading.
    private func bringBack(
        _ row: QueueMovingRow,
        _ change: QueueMotionChange,
        taken: inout Set<Int>
    ) -> QueueRowDistance? {
        guard let picture = row.picture else {
            preconditionFailure("a row that fades has a picture")
        }
        let back = change.rows.indices.first {
            !taken.contains($0) && picture.row.returns(as: change.rows[$0])
        }
        guard let back else {
            scroll(picture, with: change)
            return nil
        }
        taken.insert(back)
        return bring(row, picture, to: back, change)
    }

    /// Takes the row that `picture` shows to the row at `index`: its view shows
    /// it from now when that place is on screen, and otherwise the picture goes
    /// on to the place. Gives how far that moves and fades the row, from where
    /// the picture has it.
    private func bring(
        _ row: QueueMovingRow,
        _ picture: QueueRowPicture,
        to index: Int,
        _ change: QueueMotionChange
    ) -> QueueRowDistance {
        let place = table.rect(ofRow: index)
        let distance = QueueRowDistance(
            below: (picture.frame.minY - change.offsetBefore)
                - (place.minY - view.minY),
            fade: picture.alphaValue - 1
        )
        if shows(place) {
            run(row, on: nil)
            picture.removeFromSuperview()
            row.shown = .view(index)
        }
        else {
            picture.frame = place
            picture.alphaValue = 1
            row.shown = .picture(picture, index: index)
        }
        return distance
    }

    /// Adds `picture` to the table where `leaving` says its row goes.
    private func put(
        _ picture: QueueRowPicture,
        as leaving: BridgeQueueLeavingRow
    ) {
        picture.frame.origin.y = view.minY + leaving.to
        picture.alphaValue = leaving.opacityTo
        table.addSubview(picture)
        picture.layer?.zPosition = QueueDepth.picture
    }

    private func distance(
        of leaving: BridgeQueueLeavingRow
    ) -> QueueRowDistance {
        QueueRowDistance(
            below: leaving.from - leaving.to,
            fade: 1 - leaving.opacityTo
        )
    }

    /// Keeps `picture` at its place in the view when `change` scrolled the
    /// table.
    private func scroll(
        _ picture: QueueRowPicture,
        with change: QueueMotionChange
    ) {
        picture.frame.origin.y += view.minY - change.offsetBefore
    }
}
