import AppKit
import BaeKitViews
import Observation
import SwiftUI
import Testing

@testable import baeWorkBudgets
@testable import ShotsHarness
@testable import bae
@testable import baeAppTestSupport
@testable import baeTestSupport

/// A counted view with no work of its own does, in each container the app's
/// views stand in, no more SwiftUI work than the default budget allows: what
/// goes over the budget is a view's own work.
@MainActor
@Suite("WorkBudgetBaseline")
struct WorkBudgetBaselineTests {
    @Observable
    @MainActor
    final class Words {
        var text = "a"
    }

    private struct Empty: View {
        @CountsBody(Empty.self)
        private var countsBody

        var body: some View {
            Color.clear.countsLayout(countsBody)
        }
    }

    private struct Label: View {
        let words: Words

        var body: some View { Text(words.text) }
    }

    enum Container: CaseIterable {
        case stacks, scrollView, lazyGrid, mainWindow
    }

    @ViewBuilder
    private func content(of container: Container, _ words: Words) -> some View {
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
        case .mainWindow:
            MacMainWindow(showSidePane: { true }) {
                Empty().frame(height: 56)
            } content: {
                VStack {
                    Label(words: words)
                    Empty()
                }
            } queuePanel: {
                Empty().frame(width: 200)
            } nowPlayingBar: {
                Empty().frame(height: 80)
            }
        }
    }

    @Test(
        "An empty view stays within the default budget",
        arguments: Container.allCases
    )
    func emptyViewStaysWithinTheDefaultBudget(container: Container) async throws
    {
        let counter = ViewWorkCounter()
        let words = Words()
        try await AppHostedWindow.with(
            content(of: container, words)
                .environment(\.viewWorkCounter, counter),
            in: .stores,
            size: NSSize(width: 900, height: 600)
        ) { window, _ in
            counter.startInteraction()
            try await AppHostedWindow.putOnDisplay(window)
            try await Wait.untilSettled(window: window, core: nil)
            expectDefaultBudget(counter, after: "the window appears")

            counter.startInteraction()
            words.text = "a much longer line of words"
            try await Wait.untilSettled(window: window, core: nil)
            expectDefaultBudget(counter, after: "a sibling's words change")

            counter.startInteraction()
            window.setContentSize(NSSize(width: 1000, height: 700))
            try await Wait.untilSettled(window: window, core: nil)
            expectDefaultBudget(counter, after: "the window resizes")
        }
    }

    private func expectDefaultBudget(
        _ counter: ViewWorkCounter,
        after change: String
    ) {
        for (view, counts) in counter.allWork {
            for work in ViewWork.allCases {
                guard
                    let budget = WorkBudgets.defaultBudget(
                        of: work,
                        for: counts,
                        turns: counter.layoutTurns
                    )
                else { continue }
                #expect(
                    counts.count(of: work) <= budget,
                    "after \(change), \(view) did \(counts.count(of: work)) \(work) over \(budget) in \(counter.layoutTurns) turns"
                )
            }
        }
    }
}
