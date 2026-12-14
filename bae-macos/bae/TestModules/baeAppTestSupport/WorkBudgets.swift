import BaeKitViews

/// An interaction the person has with the app, which one interaction test
/// performs.
enum Interaction {
    /// A click on an album's card in the grid opens the album's detail.
    case openAlbumDetail
    /// A click on Less or More changes the album header's Detail setting.
    case changeAlbumDetail
    /// Return in the release editor's typed search lists the releases the
    /// catalog answers with.
    case searchCatalog
}

extension ViewWork {
    /// The default budget of this work for a view type whose instances did
    /// `counts` in an interaction in which the window laid out in `turns`
    /// turns.
    fileprivate func defaultBudget(for counts: ViewCounts, turns: Int) -> Int {
        switch self {
        case .body: counts.instances
        case .size: 2 * counts.laidOut * turns
        case .placement: counts.laidOut * turns
        case .alignment: 2 * counts.laidOut * turns
        }
    }
}

/// The SwiftUI work each view type may do in one interaction. By default, for
/// each view type: one body run for each of its instances that ran its body,
/// and in each turn in which the window laid out, two size questions, one
/// placement and two alignment questions for each view of its bodies that
/// SwiftUI laid out. The window lays out in at most `layoutTurns` turns.
///
/// A view type or an interaction that needs more has an entry in
/// `exceptions` or `turnExceptions`, with the number it needs and why.
enum WorkBudgets {
    /// The turns of the main run loop in which the window may lay out in one
    /// interaction.
    static let layoutTurns = 2

    /// `view` may do `number` of `work` in `interaction`, for `reason`.
    struct Exception {
        let view: String
        let interaction: Interaction
        let work: ViewWork
        let number: Int
        let reason: String
    }

    /// `interaction` may lay the window out in `turns` turns, for `reason`.
    struct TurnException {
        let interaction: Interaction
        let turns: Int
        let reason: String
    }

    private static let turnExceptions = [
        openAlbumDetailTurns, changeAlbumDetailTurns, searchCatalogTurns,
    ]

    private static let exceptions =
        openAlbumDetailExceptions + changeAlbumDetailExceptions
        + searchCatalogExceptions

    /// Each view type whose work in `interaction` `counter` counted over its
    /// budget, with its counts and its budget, and the window, when it laid
    /// out in more turns than its budget.
    @MainActor
    static func overBudget(
        _ interaction: Interaction,
        counter: ViewWorkCounter
    ) -> [String] {
        let turns = counter.layoutTurns
        let turnBudget =
            turnExceptions.first { $0.interaction == interaction }?.turns
            ?? layoutTurns
        var over: [String] = []
        if turns > turnBudget {
            over.append(
                "the window laid out in \(turns) turns, over its budget of \(turnBudget)"
            )
        }
        for (view, counts) in counter.allWork.sorted(by: { $0.key < $1.key }) {
            let exceeded = ViewWork.allCases.compactMap { work -> String? in
                let budget =
                    exceptions.first {
                        $0.view == view && $0.interaction == interaction
                            && $0.work == work
                    }?
                    .number ?? work.defaultBudget(for: counts, turns: turns)
                let count = counts.count(of: work)
                return count > budget
                    ? "\(work) \(count), budget \(budget)" : nil
            }
            if !exceeded.isEmpty {
                over.append(
                    "\(view) (\(counts.instances) ran their body, \(counts.laidOut) laid out): "
                        + exceeded.joined(separator: ", ")
                )
            }
        }
        return over
    }
}
