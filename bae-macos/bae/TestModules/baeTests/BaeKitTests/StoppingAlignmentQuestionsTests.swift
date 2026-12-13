import AppKit
import BaeKitViews
import SwiftUI
import Testing

@MainActor
@Suite("Stopping alignment questions")
struct StoppingAlignmentQuestionsTests {
    private func fittingSize(of view: some View) -> CGSize {
        NSHostingView(rootView: view).fittingSize
    }

    @Test("empty content takes no room")
    func emptyContent() {
        #expect(
            fittingSize(of: EmptyView().stoppingAlignmentQuestions()) == .zero
        )
    }

    @Test("grouped content takes the room of its largest views")
    func groupedContent() {
        let group = Group {
            Color.clear.frame(width: 40, height: 10)
            Color.clear.frame(width: 20, height: 30)
        }
        #expect(
            fittingSize(of: group.stoppingAlignmentQuestions())
                == CGSize(width: 40, height: 30)
        )
    }
}
