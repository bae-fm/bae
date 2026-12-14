#if DEBUG
    import BaeKitViews

    /// An app's budgets of SwiftUI work: the work each view type may do in one
    /// interaction. By default, for each view type: one body run for each of
    /// its instances that ran its body, and in each turn in which the window
    /// laid out, two size questions, one placement and two alignment questions
    /// for each view of its bodies that SwiftUI laid out. The window lays out
    /// in at most `layoutTurns` turns.
    ///
    /// A view type or an interaction that needs more has an entry in
    /// `exceptions` or `turnExceptions`, with the number it needs and why.
    public protocol WorkBudgetTable {
        /// The app's interactions, each of which one interaction test
        /// performs.
        associatedtype BudgetedInteraction: Equatable & Sendable
        static var turnExceptions:
            [WorkBudgetTurnException<BudgetedInteraction>]
        { get }
        static var exceptions: [WorkBudgetException<BudgetedInteraction>] {
            get
        }
    }

    /// `view` may do `number` of `work` in `interaction`, for `reason`.
    public struct WorkBudgetException<Interaction: Equatable & Sendable>:
        Sendable
    {
        let view: String
        let interaction: Interaction
        let work: ViewWork
        let number: Int
        let reason: String
    }

    /// `interaction` may lay the window out in `turns` turns, for `reason`.
    public struct WorkBudgetTurnException<Interaction: Equatable & Sendable>:
        Sendable
    {
        let interaction: Interaction
        let turns: Int
        let reason: String

        public init(interaction: Interaction, turns: Int, reason: String) {
            self.interaction = interaction
            self.turns = turns
            self.reason = reason
        }
    }

    extension ViewWork {
        /// The default budget of this work for a view type whose instances did
        /// `counts` in an interaction in which the window laid out in `turns`
        /// turns.
        fileprivate func defaultBudget(for counts: ViewCounts, turns: Int)
            -> Int
        {
            switch self {
            case .body: counts.instances
            case .size: 2 * counts.laidOut * turns
            case .placement: counts.laidOut * turns
            case .alignment: 2 * counts.laidOut * turns
            }
        }
    }

    extension WorkBudgetTable {
        public typealias Exception = WorkBudgetException<BudgetedInteraction>
        public typealias TurnException = WorkBudgetTurnException<
            BudgetedInteraction
        >

        /// The turns of the main run loop in which the window may lay out in
        /// one interaction.
        public static var layoutTurns: Int { 2 }

        /// An exception for each number of `numbers`, which give each view
        /// type's numbers in `interaction` with why it needs them.
        public static func exceptions(
            of interaction: BudgetedInteraction,
            _ numbers: [(reason: String, views: [String: [ViewWork: Int]])]
        ) -> [Exception] {
            numbers.flatMap { reason, views in
                views.flatMap { view, works in
                    works.map { work, number in
                        Exception(
                            view: view,
                            interaction: interaction,
                            work: work,
                            number: number,
                            reason: reason
                        )
                    }
                }
            }
        }

        /// Each view type whose work in `interaction` `counter` counted over
        /// its budget, with its counts and its budget, and the window, when it
        /// laid out in more turns than its budget.
        @MainActor
        public static func overBudget(
            _ interaction: BudgetedInteraction,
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
            for (view, counts) in counter.allWork.sorted(by: { $0.key < $1.key }
            ) {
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
#endif
