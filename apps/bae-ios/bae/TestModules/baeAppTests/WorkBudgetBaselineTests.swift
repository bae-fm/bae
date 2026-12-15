import BaeKitViews
import Observation
import SwiftUI
import WorkBudgetTable
import XCTest

@testable import baeAppTestSupport
@testable import IosComponents

/// A counted view with no work of its own does, in each container the app's
/// views stand in, no more SwiftUI work than the default budget allows, and
/// the window lays out in no more turns than the default allows: what goes
/// over the budget is a view's own work. The window's root chain is the app's:
/// a `UIHostingController` in a window scene (`HostedScreen`).
final class WorkBudgetBaselineTests: XCTestCase {
    @Observable
    @MainActor
    final class Size {
        var height: CGFloat = 400
    }

    typealias Words = WorkBudgetBaseline.Words
    typealias Empty = WorkBudgetBaseline.Empty
    typealias Label = WorkBudgetBaseline.Label

    enum Container {
        case shared(WorkBudgetBaseline.Container)
        case screen
    }

    private struct Content: View {
        let container: Container
        let words: Words
        let size: Size

        var body: some View {
            Group {
                switch container {
                case .shared(let shared):
                    WorkBudgetBaseline.content(of: shared, words)
                case .screen:
                    IosScreen(Text("Title"), back: Text("Back")) {
                        VStack {
                            Label(words: words)
                            Empty()
                        }
                    }
                }
            }
            .frame(height: size.height)
        }
    }

    @MainActor
    func testAnEmptyViewInStacksStaysWithinTheDefaultBudget() async throws {
        try await expectEmptyViewWithinBudget(in: .shared(.stacks))
    }

    @MainActor
    func testAnEmptyViewInAScrollViewStaysWithinTheDefaultBudget() async throws {
        try await expectEmptyViewWithinBudget(in: .shared(.scrollView))
    }

    @MainActor
    func testAnEmptyViewInALazyGridStaysWithinTheDefaultBudget() async throws {
        try await expectEmptyViewWithinBudget(in: .shared(.lazyGrid))
    }

    @MainActor
    func testAnEmptyViewInAScreenStaysWithinTheDefaultBudget() async throws {
        try await expectEmptyViewWithinBudget(in: .screen)
    }

    @MainActor
    private func expectEmptyViewWithinBudget(in container: Container) async throws {
        let words = Words()
        let size = Size()
        let screen = try await HostedScreen.view(
            Content(container: container, words: words, size: size),
            for: self
        )
        try await screen.untilSettled("the view to appear")
        expectDefaultBudget(screen.work, "the window appears")

        screen.work.startInteraction()
        words.text = "a much longer line of words"
        try await screen.untilSettled("the sibling's words to change")
        expectDefaultBudget(screen.work, "a sibling's words change")

        screen.work.startInteraction()
        size.height = 300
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
        for over in WorkBudgets.overDefaultBudget(counter: counter) {
            XCTFail("after \(change), \(over)")
        }
    }
}
