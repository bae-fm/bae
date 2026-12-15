#if DEBUG
    import BaeKitViews
    import Observation
    import SwiftUI

    /// The views of the baseline tests, which check that a counted view with
    /// no work of its own, in each container an app's views stand in, stays
    /// within the default budget: what goes over the budget is a view's own
    /// work. Each app's test puts the views in its own root container.
    public enum WorkBudgetBaseline {
        /// Words that a test changes while a sibling of the counted view shows
        /// them.
        @Observable
        @MainActor
        public final class Words {
            public var text = "a"

            public init() {}
        }

        /// The counted view with no work of its own.
        public struct Empty: View {
            @CountsBody(Empty.self)
            private var countsBody

            public init() {}

            public var body: some View {
                Color.clear.countsLayout(countsBody)
            }
        }

        /// The sibling whose words change.
        public struct Label: View {
            let words: Words

            public init(words: Words) {
                self.words = words
            }

            public var body: some View { Text(words.text) }
        }

        /// The containers that every app's views stand in.
        public enum Container: CaseIterable, Sendable {
            case stacks, scrollView, lazyGrid
        }

        /// `container`, with the sibling and the counted view in it.
        @ViewBuilder
        public static func content(
            of container: Container,
            _ words: Words
        ) -> some View {
            switch container {
            case .stacks:
                VStack {
                    Label(words: words)
                    HStack {
                        Empty()
                        Color.clear
                    }
                }
            case .scrollView:
                ScrollView {
                    VStack {
                        Label(words: words)
                        Empty().frame(height: 100)
                    }
                }
            case .lazyGrid:
                ScrollView {
                    LazyVGrid(columns: [GridItem(.adaptive(minimum: 100))]) {
                        Label(words: words)
                        Empty().frame(height: 100)
                    }
                }
            }
        }
    }

    extension WorkBudgetTable {
        /// Each view type whose work `counter` counted over its default
        /// budget, with its counts and its budget.
        @MainActor
        public static func overDefaultBudget(
            counter: ViewWorkCounter
        ) -> [String] {
            counter.allWork.sorted { $0.key < $1.key }
                .flatMap { view, counts in
                    ViewWork.allCases.compactMap { work -> String? in
                        guard
                            let budget = defaultBudget(of: work, for: counts)
                        else { return nil }
                        let count = counts.count(of: work)
                        return count > budget
                            ? "\(view) did \(count) \(work), budget \(budget)"
                            : nil
                    }
                }
        }
    }
#endif
