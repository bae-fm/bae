import AppKit
import BaeKitViews
import Observation
import SwiftUI
import Testing
import WorkBudgetTable

@testable import ShotsHarness
@testable import bae
@testable import baeAppTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// A counted view with no work of its own does, in each container the app's
/// views stand in, no more SwiftUI work than the default budget allows: what
/// goes over the budget is a view's own work.
@MainActor
@Suite("WorkBudgetBaseline")
struct WorkBudgetBaselineTests {
    typealias Words = WorkBudgetBaseline.Words
    typealias Empty = WorkBudgetBaseline.Empty
    typealias Label = WorkBudgetBaseline.Label

    enum Container: CaseIterable, Sendable {
        case shared(WorkBudgetBaseline.Container)
        case mainWindow

        static var allCases: [Container] {
            WorkBudgetBaseline.Container.allCases.map { .shared($0) }
                + [.mainWindow]
        }
    }

    @ViewBuilder
    private func content(of container: Container, _ words: Words) -> some View {
        switch container {
        case .shared(let shared):
            WorkBudgetBaseline.content(of: shared, words)
        case .mainWindow:
            MacMainWindow(
                showSidePane: { true },
                titleBar: { Empty().frame(height: 56) },
                content: {
                    VStack {
                        Label(words: words)
                        Empty()
                    }
                },
                queuePanel: { Empty().frame(width: 200) },
                nowPlayingBar: { Empty().frame(height: 80) }
            )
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
        let size = NSSize(width: 900, height: 600)
        // The window takes its largest size from its content, and an adaptive
        // grid gives none, so the content fills the window it is given.
        try await AppHostedWindow.with(
            content(of: container, words)
                .frame(maxWidth: .infinity, maxHeight: .infinity)
                .environment(\.viewWorkCounter, counter),
            in: .stores,
            size: size
        ) { window, _ in
            #expect(window.frame.size == size)
            counter.startInteraction()
            try AppHostedWindow.putOnDisplay(window)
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
        for over in WorkBudgets.overDefaultBudget(counter: counter) {
            Issue.record("after \(change), \(over)")
        }
    }
}
