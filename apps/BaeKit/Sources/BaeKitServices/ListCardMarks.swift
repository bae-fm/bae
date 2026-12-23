import BaeKit
import Observation

/// Which row of a list's window each card whose detail a screen shows is.
/// A view observes each card's mark apart from the list's rows and from the
/// other cards' marks, so that an answer that marks another card draws
/// nothing again.
@MainActor
final class ListCardMarks {
    /// One card's mark.
    @Observable
    final class Mark {
        /// What the view's last answer says of the card, nil when it doesn't
        /// name it.
        var row: BridgeAlbumDetailRow?

        init(_ row: BridgeAlbumDetailRow?) {
            self.row = row
        }
    }

    /// The cards whose rows the list's views mark.
    private(set) var asked: [BridgeAlbumCard] = []
    /// What the view's last answer says of the cards, nil before a view of
    /// a list that marks rows answers.
    private var answered: [BridgeAlbumDetailRow]?
    /// The mark of each card a view read.
    private var marks: [BridgeAlbumCard: Mark] = [:]

    /// Ask for the marks of `cards`, and return whether a view must be told.
    /// When each of them is asked for already, the views keep marking the
    /// others too, so that a detail that closes runs no read.
    func ask(_ cards: [BridgeAlbumCard]) -> Bool {
        guard !cards.allSatisfy(asked.contains) else { return false }
        asked = cards
        marks = marks.filter { cards.contains($0.key) }
        return true
    }

    func take(_ rows: [BridgeAlbumDetailRow]?) {
        answered = rows
        for (card, mark) in marks {
            let row = answer(for: card)
            if mark.row != row {
                mark.row = row
            }
        }
    }

    func row(of card: BridgeAlbumCard) -> BridgeAlbumDetailRow? {
        if let mark = marks[card] { return mark.row }
        let mark = Mark(answer(for: card))
        marks[card] = mark
        return mark.row
    }

    private func answer(for card: BridgeAlbumCard) -> BridgeAlbumDetailRow? {
        answered?.first { $0.card == card }
    }
}
