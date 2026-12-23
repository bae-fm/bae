import BaeKit
import Observation

/// Which row of the album list's window each card whose detail a screen shows
/// is: the list's views are told the cards, and their answers say the rows. A
/// view observes each card's mark apart from the list's rows and from the
/// other cards' marks, so that an answer that marks another card draws
/// nothing again.
@MainActor
public final class AlbumCardMarks {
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
    private var asked: [BridgeAlbumCard] = []
    /// What the view's last answer says of the cards, nil before a view
    /// answers.
    private var answered: [BridgeAlbumDetailRow]?
    /// The mark of each card a view read.
    private var marks: [BridgeAlbumCard: Mark] = [:]
    /// Tells the list's open view the cards; nil while the list has none.
    private var tellView: (@Sendable ([BridgeAlbumCard]) -> Void)?

    public init() {}

    /// Ask the list's views for the marks of `cards`. When each of them is
    /// asked for already, the views keep marking the others too, so that a
    /// detail that closes runs no read.
    public func ask(_ cards: [BridgeAlbumCard]) {
        guard !cards.allSatisfy(asked.contains) else { return }
        asked = cards
        marks = marks.filter { cards.contains($0.key) }
        tellView?(cards)
    }

    /// The list opened a view, which `tell` gives the cards: those asked for
    /// already, and each later set until the list drops the view, which the
    /// returned call says.
    public func opened(
        _ tell: @escaping @Sendable ([BridgeAlbumCard]) -> Void
    ) -> @MainActor @Sendable () -> Void {
        tellView = tell
        if !asked.isEmpty {
            tell(asked)
        }
        return { [weak self] in self?.tellView = nil }
    }

    /// What an answer of the view says of the cards, nil before the view was
    /// given any.
    public func take(_ rows: [BridgeAlbumDetailRow]?) {
        answered = rows
        for (card, mark) in marks {
            let row = answer(for: card)
            if mark.row != row {
                mark.row = row
            }
        }
    }

    /// What the last answer says of `card`. Observation tracks each card's
    /// mark apart.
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
