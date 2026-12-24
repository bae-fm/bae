import BaeKit
import Observation

/// Which row of the album list's window each card a screen follows is: the
/// list's views are told the cards, and their answers say the rows. A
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
        private(set) var row: BridgeAlbumMarkedRow?
        /// What a view that draws the card observes until an answer names it:
        /// `take` says it changed for an answer that names the card anywhere
        /// but where the view draws it, which is another row than
        /// `drawnRow`, none of the window's, or another artist's group than
        /// the card's. The mark stores no value for it.
        var elsewhere: Void { access(keyPath: \.elsewhere) }
        /// The row of the window that the view which reads the mark draws the
        /// card in, nil when it draws it in none.
        @ObservationIgnored
        var drawnRow: Int?

        init(_ row: BridgeAlbumMarkedRow?) {
            self.row = row
        }

        /// The view's next answer says `next` of the card.
        func take(_ next: BridgeAlbumMarkedRow?) {
            if row != next {
                row = next
            }
            if let next, !isDrawn(next) {
                withMutation(keyPath: \.elsewhere) {}
            }
        }

        private func isDrawn(_ marked: BridgeAlbumMarkedRow) -> Bool {
            guard let drawnRow, let row = marked.row else { return false }
            // The flat grid's one card of an album has no group.
            return Int(row.index) == drawnRow
                && (row.sectionId == nil
                    || row.sectionId == marked.card.sectionId)
        }
    }

    /// The cards whose rows the list's views mark.
    private var asked: [BridgeAlbumCard] = []
    /// What the view's last answer says of the cards, nil before a view
    /// answers.
    private var answered: [BridgeAlbumMarkedRow]?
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
    public func take(_ rows: [BridgeAlbumMarkedRow]?) {
        answered = rows
        for (card, mark) in marks {
            mark.take(answer(for: card))
        }
    }

    /// What the last answer says of `card`. Observation tracks each card's
    /// mark apart.
    func row(of card: BridgeAlbumCard) -> BridgeAlbumMarkedRow? {
        mark(of: card).row
    }

    /// What the last answer says of `card`, for a view that draws the card in
    /// the window's row `drawnRow`, nil when it draws it in none. While no
    /// answer names the card, observation tells the view only of an answer
    /// that names it elsewhere: one that names it in `drawnRow` changes
    /// nothing the view draws.
    func row(
        of card: BridgeAlbumCard,
        drawnIn drawnRow: Int?
    ) -> BridgeAlbumMarkedRow? {
        let mark = mark(of: card)
        mark.drawnRow = drawnRow
        guard answer(for: card) == nil else { return mark.row }
        mark.elsewhere
        return nil
    }

    private func mark(of card: BridgeAlbumCard) -> Mark {
        if let mark = marks[card] { return mark }
        let mark = Mark(answer(for: card))
        marks[card] = mark
        return mark
    }

    private func answer(for card: BridgeAlbumCard) -> BridgeAlbumMarkedRow? {
        answered?.first { $0.card == card }
    }
}
