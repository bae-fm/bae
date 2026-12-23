#if DEBUG
    import BaeKitViews

    /// An app's budgets of SwiftUI work: the work each view type may do in one
    /// interaction, as `defaultBudget` says. The size, placement and alignment
    /// questions of all views together are limited for each interaction, to
    /// its entry in `layoutQuestionTotals`.
    ///
    /// A view type with a different limit has an entry in `exceptions`, with
    /// the number it needs and why.
    public protocol WorkBudgetTable {
        /// The app's interactions, each of which one interaction test
        /// performs.
        associatedtype BudgetedInteraction: Hashable & Sendable
        static var exceptions: [WorkBudgetException<BudgetedInteraction>] {
            get
        }
        /// The view types each of whose instances runs its body more than
        /// once in any interaction, by what it shows, with why.
        static var repeatedBodies: [RepeatedBody] { get }
        /// The default budget of `work` for a view type whose instances did
        /// `counts` in an interaction; `nil` for work the app limits for no
        /// view type on its own.
        static func defaultBudget(
            of work: ViewWork,
            for counts: ViewCounts
        ) -> Int?
        /// The total size, placement and alignment questions SwiftUI may ask
        /// the views in each interaction.
        static var layoutQuestionTotals: [BudgetedInteraction: Int] { get }
    }

    /// An app that also limits the run-loop turns that contain layout work.
    public protocol WorkBudgetTableWithTurns: WorkBudgetTable {
        static var turnExceptions:
            [WorkBudgetTurnException<BudgetedInteraction>]
        { get }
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

    /// Each instance of `view` may run its body `runs` times in any
    /// interaction, for `reason`.
    public struct RepeatedBody: Sendable {
        let view: String
        let runs: Int
        let reason: String

        public init(view: String, runs: Int, reason: String) {
            self.view = view
            self.runs = runs
            self.reason = reason
        }
    }

    extension WorkBudgetTable {
        public typealias Exception = WorkBudgetException<BudgetedInteraction>

        public static var repeatedBodies: [RepeatedBody] { [] }

        /// One body run for each instance that ran its body. SwiftUI's size,
        /// placement and alignment questions have no limit for each view
        /// type: SwiftUI asks a view as many as the stacks around it are
        /// deep, whatever the view holds, so `layoutQuestionTotals` limits
        /// them together for each interaction.
        public static func defaultBudget(
            of work: ViewWork,
            for counts: ViewCounts
        ) -> Int? {
            switch work {
            case .body: counts.instances
            case .size, .placement, .alignment: nil
            }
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

        /// Each view type whose work `counter` counted over its budget, with
        /// its counts and its budget. `budgetOf` gives the budget of a view's
        /// work from its default.
        @MainActor
        public static func overBudgetViews(
            counter: ViewWorkCounter,
            budgetOf: (_ view: String, _ work: ViewWork, _ byDefault: Int) ->
                Int
        ) -> [String] {
            var over: [String] = []
            for (view, counts) in counter.allWork.sorted(by: { $0.key < $1.key }
            ) {
                let exceeded = ViewWork.allCases.compactMap { work -> String? in
                    guard
                        let perView = defaultBudget(of: work, for: counts)
                    else { return nil }
                    let runs =
                        work == .body
                        ? repeatedBodies.first { $0.view == view }?.runs ?? 1
                        : 1
                    let byDefault = perView * runs
                    let budget = budgetOf(view, work, byDefault)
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

        /// The total size, placement and alignment questions SwiftUI asked.
        @MainActor
        public static func layoutQuestions(countedBy counter: ViewWorkCounter)
            -> Int
        {
            counter.allWork.values.reduce(0) { $0 + questions(of: $1) }
        }

        /// The size, placement and alignment questions SwiftUI asked one
        /// view type.
        private static func questions(of counts: ViewCounts) -> Int {
            counts.sizes + counts.placements + counts.count(of: .alignment)
        }

        /// The five view types SwiftUI asked the most questions, each with
        /// its count, for a total over its budget to say where they went.
        @MainActor
        private static func mostAsked(countedBy counter: ViewWorkCounter)
            -> String
        {
            counter.allWork
                .map { (view: $0.key, asked: questions(of: $0.value)) }
                .sorted { ($1.asked, $0.view) < ($0.asked, $1.view) }
                .prefix(5)
                .map { "\($0.view) \($0.asked)" }
                .joined(separator: ", ")
        }

        /// Print the interaction's counts to the run's log, from which the
        /// budget table's numbers are set.
        public static func printCountedWork(
            _ interaction: BudgetedInteraction,
            questions: Int,
            turns: Int
        ) {
            print(
                "COUNTED WORK | \(interaction) | \(questions) questions | \(turns) turns"
            )
        }

        /// The interaction's work that exceeded the question or body budgets.
        @MainActor
        public static func overBudgetWork(
            _ interaction: BudgetedInteraction,
            counter: ViewWorkCounter,
            layoutQuestions questions: Int
        ) -> [String] {
            var over: [String] = []
            guard let budget = layoutQuestionTotals[interaction] else {
                preconditionFailure(
                    "The test supplies no layout budget for \(interaction)."
                )
            }
            if questions > budget {
                let excess =
                    "SwiftUI asked the views \(questions) size, placement and alignment questions, over the budget of \(budget); the most went to \(mostAsked(countedBy: counter))"
                // The budgets hold what macOS 27.2's SwiftUI asks. macOS 27.0's
                // asks the views of a menu or a sheet more, as many on each run.
                if #available(macOS 27.2, *) {
                    over.append(excess)
                }
                else {
                    print(
                        "NOT CHECKED BEFORE macOS 27.2 | \(interaction) | \(excess)"
                    )
                }
            }
            over += overBudgetViews(counter: counter) { view, work, byDefault in
                exceptions.first {
                    $0.view == view && $0.interaction == interaction
                        && $0.work == work
                }?
                .number ?? byDefault
            }
            return over
        }
    }

    extension WorkBudgetTableWithTurns {
        public typealias TurnException = WorkBudgetTurnException<
            BudgetedInteraction
        >

        /// The turns of the main run loop in which the window may lay out in
        /// one interaction.
        public static var layoutTurns: Int { 2 }

        @MainActor
        public static func overBudget(
            _ interaction: BudgetedInteraction,
            counter: ViewWorkCounter
        ) -> [String] {
            let turns = counter.layoutTurns
            let questions = layoutQuestions(countedBy: counter)
            printCountedWork(interaction, questions: questions, turns: turns)
            let turnBudget =
                turnExceptions.first { $0.interaction == interaction }?.turns
                ?? layoutTurns
            let over = overBudgetWork(
                interaction,
                counter: counter,
                layoutQuestions: questions
            )
            guard turns > turnBudget else { return over }
            return [
                "the window laid out in \(turns) turns, over its budget of \(turnBudget)"
            ] + over
        }
    }
#endif
