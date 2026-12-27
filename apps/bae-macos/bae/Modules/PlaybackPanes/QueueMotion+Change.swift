import AppKit
import BaeKit
import BaeKitViews

/// A row that a change takes off the table, with a picture of it.
struct QueueLeavingRow {
    /// Where core's model says the row starts and goes.
    let row: BridgeQueueLeavingRow
    let picture: QueueRowPicture
}

/// A change of the table's rows, once the table shows the rows after it.
struct QueueMotionChange {
    /// Where core's model says the rows start, and where they go.
    let motion: BridgeQueueMotion
    /// The rows of `motion.leaving` that the table had a view of.
    let leaving: [QueueLeavingRow]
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
        guard
            let spring = springs(
                on: change.motion.spring.spring,
                bugReporter: bugReporter
            )
        else { return }
        let distances = place(change)
        if let dropped = change.dropped {
            for row in moving where row.index == dropped { row.dropped = true }
        }
        start(spring, distances)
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
            uniqueKeysWithValues: change.leaving.map { (Int($0.row.index), $0) }
        )
        // The rows that left the queue before the change go on fading at
        // their places in the view.
        for picture in moving.compactMap(\.faded) {
            scroll(picture, with: change)
        }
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
        let taken = Set(moving.compactMap(\.index))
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
        scroll(picture, with: change)
        let distance = distance(of: picture, from: place)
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
