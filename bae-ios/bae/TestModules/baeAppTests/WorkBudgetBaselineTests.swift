import BaeKitViews
import Observation
import SwiftUI
import XCTest

@testable import IosComponents

/// A counted view with no work of its own does, in each container the app's
/// views stand in, no more SwiftUI work than the default budget allows, and
/// the window lays out in no more turns than the default allows: what goes
/// over the budget is a view's own work. The window's root chain is the app's:
/// a `UIHostingController` in a window scene (`HostedScreen`).
final class WorkBudgetBaselineTests: XCTestCase {
    @Observable
    @MainActor
    final class Words {
        var text = "a"
        var height: CGFloat = 400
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
        case stacks, scrollView, lazyGrid, screen
    }

    private struct Content: View {
        let container: Container
        let words: Words

        var body: some View {
            Group {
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
                case .screen:
                    IosScreen(Text("Title"), back: Text("Back")) {
                        VStack {
                            Label(words: words)
                            Empty()
                        }
                    }
                }
            }
            .frame(height: words.height)
        }
    }

    @MainActor
    func testAnEmptyViewInStacksStaysWithinTheDefaultBudget() async throws {
        try await expectEmptyViewWithinBudget(in: .stacks)
    }

    @MainActor
    func testAnEmptyViewInAScrollViewStaysWithinTheDefaultBudget() async throws {
        try await expectEmptyViewWithinBudget(in: .scrollView)
    }

    @MainActor
    func testAnEmptyViewInALazyGridStaysWithinTheDefaultBudget() async throws {
        try await expectEmptyViewWithinBudget(in: .lazyGrid)
    }

    @MainActor
    func testAnEmptyViewInAScreenStaysWithinTheDefaultBudget() async throws {
        try await expectEmptyViewWithinBudget(in: .screen)
    }

    @MainActor
    private func expectEmptyViewWithinBudget(in container: Container) async throws {
        let words = Words()
        let screen = try await HostedScreen.view(
            Content(container: container, words: words),
            for: self
        )
        try await screen.untilSettled("the view to appear")
        expectDefaultBudget(screen.work, "the window appears")

        screen.work.startInteraction()
        words.text = "a much longer line of words"
        try await screen.untilSettled("the sibling's words to change")
        expectDefaultBudget(screen.work, "a sibling's words change")

        screen.work.startInteraction()
        words.height = 300
        try await screen.untilSettled("the container's size to change")
        expectDefaultBudget(screen.work, "the container's size changes")
    }

    @MainActor
    private func expectDefaultBudget(_ counter: ViewWorkCounter, _ change: String) {
        XCTAssertLessThanOrEqual(
            counter.layoutTurns,
            WorkBudgets.layoutTurns,
            "after \(change), the window laid out in \(counter.layoutTurns) turns"
        )
        for (view, counts) in counter.allWork {
            for work in ViewWork.allCases {
                guard
                    let budget = WorkBudgets.defaultBudget(
                        of: work,
                        for: counts,
                        turns: counter.layoutTurns
                    )
                else { continue }
                XCTAssertLessThanOrEqual(
                    counts.count(of: work),
                    budget,
                    "after \(change), \(view) did \(counts.count(of: work)) \(work) over \(budget) in \(counter.layoutTurns) turns"
                )
            }
        }
    }
}
