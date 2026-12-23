import BaeKit
import BaeKitServices

/// Where the grid puts one card's detail in the rows it is about to draw.
///
/// The list's window marks which of its rows is the card, and core's place
/// for the card is read apart. In one state of the library, core's place is
/// inside the window's span exactly when the window marks a row for the
/// card, so a place inside the span with no marked row shows that the two
/// answers come from different states. The rule compares positions, never
/// album ids.
enum AlbumGridDetailPlace: Equatable {
    /// Under the card at this list position, in the artist's group
    /// `sectionId`; nil in a flat grid.
    case at(Int, sectionId: String?)
    /// A newer answer is on its way: the grid keeps drawing what it drew.
    case wait
    /// The grid draws no detail for the card.
    case unplaced
}

extension AlbumGridDetailPlace {
    /// The place of one card's detail.
    ///
    /// - Parameters:
    ///   - marked: what the list's last answer says of the card, nil when it
    ///     doesn't name the card.
    ///   - window: the list's window as it last delivered it, nil before it
    ///     has.
    ///   - place: core's place for the card: nil before it answers, and an
    ///     answer of nil when core places no such card. Read only when the
    ///     window marks no row for the card, so that a view whose detail the
    ///     window places draws nothing again as the place arrives.
    ///   - placeFailed: whether the read of the place failed.
    ///   - underDrawnDetail: whether the grid draws the card's album's detail
    ///     now.
    ///   - anotherOrder: whether the grid drew another list than the one it is
    ///     about to draw.
    ///   - listFailed: whether a read of the list failed, after which the
    ///     answer the grid would wait for may not come before the next write.
    ///   - grouping: the groups of the rows about to be drawn.
    ///   - totalCount: how many positions those rows have when flat.
    init(
        marked: BridgeAlbumDetailRow?,
        window: ListViewDelivery<BridgeAlbumAppearance>?,
        place: @autoclosure () -> BridgeAlbumPlace??,
        placeFailed: Bool,
        underDrawnDetail: Bool,
        anotherOrder: Bool,
        listFailed: Bool,
        grouping: AlbumGridGrouping,
        totalCount: Int
    ) {
        if placeFailed {
            self = .unplaced
            return
        }
        let found: AlbumGridDetailPlace =
            switch Self.answered(
                marked: marked,
                window: window,
                place: place,
                underDrawnDetail: underDrawnDetail,
                anotherOrder: anotherOrder
            ) {
            case .position(let position):
                Self.inRows(
                    position,
                    grouping: grouping,
                    totalCount: totalCount
                )
            case .wait: .wait
            case .unplaced: .unplaced
            }
        self = found == .wait && listFailed ? .unplaced : found
    }

    /// The card at `position` in the rows about to be drawn. A position they
    /// lack waits: the window or the place answered before the count or the
    /// sections.
    private static func inRows(
        _ position: Int,
        grouping: AlbumGridGrouping,
        totalCount: Int
    ) -> AlbumGridDetailPlace {
        switch grouping {
        case .flat:
            return position < totalCount
                ? .at(position, sectionId: nil) : .wait
        case .byArtist(let sections):
            guard let group = sections.group(ofPosition: position) else {
                return .wait
            }
            return .at(position, sectionId: sections[group].id)
        }
    }

    /// What the window's marks and core's place say of the card, before the
    /// rows about to be drawn are asked for the position.
    private enum Answer {
        case position(Int)
        case wait
        case unplaced
    }

    /// The place as the window's marks and core's place answer it.
    private static func answered(
        marked: BridgeAlbumDetailRow?,
        window: ListViewDelivery<BridgeAlbumAppearance>?,
        place: () -> BridgeAlbumPlace??,
        underDrawnDetail: Bool,
        anotherOrder: Bool
    ) -> Answer {
        if let window, let row = marked?.row {
            return .position(window.start + Int(row))
        }
        let answer = place()
        // A card that left the list is never waited for, whether or not the
        // list's answer names it yet.
        if case .some(nil) = answer { return .unplaced }
        guard let window, marked != nil else {
            return underDrawnDetail || anotherOrder ? .wait : .unplaced
        }
        guard case .some(let found?) = answer else {
            return anotherOrder ? .wait : .unplaced
        }
        let position = Int(found.position)
        let span = window.start..<(window.start + window.rows.count)
        return span.contains(position) ? .wait : .position(position)
    }
}
