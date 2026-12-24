import BaeKit
import CoreGraphics
import os.log

private let albumGridViewportLogger = Logger.bae("AlbumGridViewport")

/// What the grid hands core for a layout pass.
extension AlbumGridViewport {
    /// How far past the view the grid builds its rows, in view heights:
    /// whole steps of half a screen, so that the built span changes only once
    /// the scroll has gone half a screen, and the visible area stays three
    /// quarters of a screen inside it.
    private static let reach = BridgeAlbumGridReach(
        step: 0.5,
        above: 0.75,
        below: 2.25
    )

    /// What core lays the rows of `names` out from, nil until the grid has
    /// measured a card with and without its artist line, a heading when it
    /// shows one, and the detail.
    func measures(
        of names: AlbumGridNames,
        at metrics: BridgeAlbumGridMetrics
    ) -> BridgeAlbumGridMeasures? {
        guard let area, let cardText = heights.cardText,
            let cardTextWithoutArtists = heights.cardTextWithoutArtists
        else { return nil }
        var heading: CGFloat = 0
        if !names.model.sections.isEmpty {
            guard let measured = heights.heading else { return nil }
            heading = measured
        }
        var detail: BridgeAlbumGridOpenDetail?
        if let card = names.detail {
            guard let height = heights.details[card.key] else { return nil }
            detail = BridgeAlbumGridOpenDetail(
                position: UInt64(card.position),
                height: height
            )
        }
        return BridgeAlbumGridMeasures(
            metrics: metrics,
            heights: BridgeAlbumGridRowHeights(
                cardText: cardText,
                cardTextWithoutArtists: cardTextWithoutArtists,
                heading: heading
            ),
            detail: detail,
            area: area,
            reach: Self.reach
        )
    }

    /// The anchor as core takes it, nil while the list's window says that
    /// its card has left its position, and when the rows have no such slot.
    func coreAnchor(_ names: AlbumGridNames)
        -> BridgeAlbumGridAnchor?
    {
        guard let anchor else { return nil }
        if names.hasLeft(anchor.shows) {
            albumGridViewportLogger.info(
                "The list's window says the slot on top, \(String(describing: anchor.slot)), has left its position; the scroll stays at its offset"
            )
            return nil
        }
        guard let slot = names.coreSlot(of: anchor.slot) else {
            albumGridViewportLogger.warning(
                "The rows hold no place for the slot on top, \(String(describing: anchor.slot)); the scroll stays at its offset"
            )
            return nil
        }
        return BridgeAlbumGridAnchor(slot: slot, delta: anchor.delta)
    }

    /// How the anchor on `start`'s card goes into the rows of `names`, which
    /// differ from the drawn ones by `change`. Core has `placed` the card, and
    /// the latest window of the list those rows come from says `window` of
    /// it. The grid lets go of its slot when it lacks a height to lay those
    /// rows out with, which is a bug: it drew rows from the same heights.
    func carried(
        from start: AlbumGridCarryStart,
        into names: AlbumGridNames,
        placed: BridgeAlbumGridPlaced,
        window: BridgeAlbumGridWindowMark?,
        change: BridgeAlbumGridChange
    ) -> BridgeAlbumGridCarry {
        guard let measures = measures(of: names, at: start.drawn.metrics)
        else {
            reportBug(
                "carry the album on top into other rows",
                "the grid has drawn rows and lacks a height to lay other rows out with"
            )
            return .release
        }
        return names.model.list.carry(
            kept: BridgeAlbumGridKeptCard(
                anchor: BridgeAlbumGridAnchor(
                    slot: .card(UInt64(start.position)),
                    delta: start.delta
                ),
                placed: placed,
                window: window,
                offset: state.offset
            ),
            change: change,
            measures: measures
        )
    }
}
