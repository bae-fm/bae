import MacComponents
import SwiftUI

/// One change's springs on the queue's rows.
@MainActor
final class QueueSpringMotion {
    let animation: SpringMotion
    /// The table's layer, whose time the springs' begin time is converted to:
    /// a row's layer may have yet to join the window's layers.
    let host: CALayer
    /// The transactions that added its springs and have not completed.
    var transactions = 0

    init(animation: SpringMotion, host: CALayer) {
        self.animation = animation
        self.host = host
    }
}

/// How far a change moves a row and fades it from where it starts to where it
/// ends.
struct QueueRowDistance {
    /// How far below its place the row starts.
    let below: CGFloat
    /// How much more opaque than it ends the row starts.
    let fade: CGFloat
}

/// What one motion moves a row by.
struct QueueRowSpring {
    /// What a row's springs move.
    static let keyPaths = ["position.y", "opacity"]

    let motion: QueueSpringMotion
    let distance: QueueRowDistance
}

/// A row on its way.
@MainActor
final class QueueMovingRow {
    enum Shown {
        /// The row at this index of the table, which its view shows.
        case view(Int)
        /// A row that a picture shows: the one at `index` of the table while
        /// that place is off screen, or with no index one that left the queue.
        case picture(QueueRowPicture, index: Int?)
    }

    var shown: Shown
    var springs: [QueueRowSpring] = []
    /// Whether the row is the dropped one, which shows over the others.
    var dropped = false
    /// The layer that runs the springs.
    weak var layer: CALayer?

    init(_ shown: Shown) {
        self.shown = shown
    }

    /// The row's index in the table, nil once it left the queue.
    var index: Int? {
        switch shown {
        case .view(let index): index
        case .picture(_, let index): index
        }
    }

    var picture: QueueRowPicture? {
        switch shown {
        case .view: nil
        case .picture(let picture, _): picture
        }
    }

    /// The picture of a row that left the queue and fades, nil for others.
    var faded: QueueRowPicture? {
        if case .picture(let picture, nil) = shown {
            picture
        }
        else {
            nil
        }
    }
}
