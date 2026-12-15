#if DEBUG
    import BaeKitViews

    /// An app's budgets of SwiftUI work: the work each view type may do in one
    /// interaction, as `defaultBudget` says, and the turns in which the window
    /// may lay out, at most `layoutTurns`. An app whose `layoutQuestions`
    /// gives a number limits the size and alignment questions of all views
    /// together to it.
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
        /// The default budget of `work` for a view type whose instances did
        /// `counts` in an interaction in which the window laid out in `turns`
        /// turns; `nil` for work the app limits for no view type on its own.
        static func defaultBudget(
            of work: ViewWork,
            for counts: ViewCounts,
            turns: Int
        ) -> Int?
        /// The size and alignment questions SwiftUI may ask all views together
        /// in `interaction`; `nil` where the app limits them for each view
        /// type.
        static func layoutQuestions(
            in interaction: BudgetedInteraction
        ) -> Int?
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

    extension WorkBudgetTable {
        public typealias Exception = WorkBudgetException<BudgetedInteraction>
        public typealias TurnException = WorkBudgetTurnException<
            BudgetedInteraction
        >

        /// The turns of the main run loop in which the window may lay out in
        /// one interaction.
        public static var layoutTurns: Int { 2 }

        /// One body run for each instance that ran its body, and in each turn
        /// two size questions, one placement and two alignment questions for
        /// each view of the type's bodies that SwiftUI laid out.
        public static func defaultBudget(
            of work: ViewWork,
            for counts: ViewCounts,
            turns: Int
        ) -> Int? {
            switch work {
            case .body: counts.instances
            case .size: 2 * counts.laidOut * turns
            case .placement: counts.laidOut * turns
            case .alignment: 2 * counts.laidOut * turns
            }
        }

        public static func layoutQuestions(
            in _: BudgetedInteraction
        ) -> Int? {
            nil
        }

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
        /// its budget, with its counts and its budget, the window, when it
        /// laid out in more turns than its budget, and the size and alignment
        /// questions, when there were more than the interaction's budget.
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
            let questions = counter.allWork.values.reduce(0) {
                $0 + $1.sizes + $1.count(of: .placement)
                    + $1.count(of: .alignment)
            }
            if let budget = layoutQuestions(in: interaction), questions > budget
            {
                over.append(
                    "SwiftUI asked the views \(questions) size, placement and alignment questions, over the budget of \(budget)"
                )
            }
            for (view, counts) in counter.allWork.sorted(by: { $0.key < $1.key }
            ) {
                let exceeded = ViewWork.allCases.compactMap { work -> String? in
                    guard
                        let byDefault = defaultBudget(
                            of: work,
                            for: counts,
                            turns: turns
                        )
                    else { return nil }
                    let budget =
                        exceptions.first {
                            $0.view == view && $0.interaction == interaction
                                && $0.work == work
                        }?
                        .number ?? byDefault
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
