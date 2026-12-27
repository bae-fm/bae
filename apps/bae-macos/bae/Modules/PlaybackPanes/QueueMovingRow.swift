import MacComponents
import SwiftUI

/// One change's springs.
@MainActor
final class QueueSpringMotion {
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
}
