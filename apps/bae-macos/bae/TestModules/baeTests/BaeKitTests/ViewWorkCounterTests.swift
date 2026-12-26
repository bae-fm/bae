import SwiftUI
import Testing

@testable import BaeKitViews

/// Which of SwiftUI's layout questions the counter counts.
///
/// Spec, §11.6: a run counts a layout question the first time SwiftUI asks a
/// view it, and lengths that differ by a rounding error make one question.
@MainActor
@Suite("View work counter")
struct ViewWorkCounterTests {
    /// How many of `questions`, asked of one view in turn, the counter counts.
    private func counted(_ questions: [LayoutQuestion]) -> Int {
        let counter = ViewWorkCounter()
        let node = CountedNode()
        for question in questions {
            counter.countLayout(question, of: "Row", node: node)
        }
        guard let work = counter.work(of: "Row") else { return 0 }
        return work.sizes + work.placements + work.count(of: .alignment)
    }

    /// 65 as SwiftUI's arithmetic gives it on a screen with three pixels to a
    /// point.
    private let almost65: CGFloat = 65.0.nextDown

    @Test
    func lengthsARoundingErrorApartAreOneQuestion() {
        let exact = ProposedViewSize(width: 65, height: nil)
        let almost = ProposedViewSize(width: almost65, height: nil)
        let bounds = CGRect(x: 65, y: 0, width: 24, height: 24)
        let near = CGRect(x: almost65, y: 0, width: 24, height: 24)
        #expect(
            counted([
                .size(exact), .size(almost),
                .placement(exact, in: bounds), .placement(almost, in: near),
                .alignment(.vertical(.center), exact, in: bounds),
                .alignment(.vertical(.center), almost, in: near),
            ]) == 3
        )
    }

    @Test
    func lengthsAPixelApartAreTwoQuestions() {
        #expect(
            counted([
                .size(ProposedViewSize(width: 65, height: 44)),
                .size(ProposedViewSize(width: 65 + 1.0 / 3, height: 44)),
            ]) == 2
        )
    }

    @Test
    func unboundedAndAbsentLengthsStayApart() {
        #expect(
            counted([
                .size(ProposedViewSize(width: .infinity, height: nil)),
                .size(
                    ProposedViewSize(
                        width: .greatestFiniteMagnitude,
                        height: nil
                    )
                ),
                .size(ProposedViewSize(width: nil, height: nil)),
                .size(ProposedViewSize(width: 0, height: nil)),
            ]) == 4
        )
    }
}
