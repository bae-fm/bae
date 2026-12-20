import BaeKit
import SwiftUI

#if DEBUG
    extension View {
        /// Counts each time SwiftUI asks each view of a body for its size,
        /// places it, or asks where one of its alignment guides is.
        /// `counted` is the value of the `CountsBody` of the view whose body
        /// this ends, which gives the counter and the name the counts are
        /// kept under. Each view of the body stays a child of the body's
        /// parent, as it is without the count. With no counter the body is
        /// unchanged. The modifier reads no environment of its own, so that a
        /// change of the environment runs no modifier body that would build
        /// the views of the body again.
        public func countsLayout(_ counted: CountedBody) -> some View {
            modifier(CountsLayout(counted: counted))
        }
    }

    private struct CountsLayout: ViewModifier {
        let counted: CountedBody

        func body(content: Content) -> some View {
            // Both apps run on systems that have `ForEach(subviews:)`, which
            // BaeKit's oldest systems lack.
            if let counter = counted.counter, #available(macOS 15, iOS 18, *) {
                ForEach(subviews: content) { subview in
                    let piece = subview.containerValues.layoutPiece
                    CountingLayout(counter: counter, view: counted.view) {
                        subview
                    }
                    // The wrapping layout hides what the view inside says
                    // about itself, so say it again around it.
                    .containerValue(\.layoutPiece, piece)
                    .layoutValue(key: LayoutPieceKey.self, value: piece)
                }
            }
            else {
                content
            }
        }
    }

    /// Passes its one child the proposal, place and alignment guides it gets,
    /// and counts each request on `counter` under `view`. Its cache is the
    /// mark of the view it wraps, which SwiftUI keeps while the view stays.
    private struct CountingLayout: Layout {
        let counter: ViewWorkCounter
        /// The name the counter counts under (`ViewWorkNames`).
        let view: String

        func makeCache(subviews: Subviews) -> CountedNode {
            CountedNode()
        }

        /// Keeps the mark: SwiftUI's default makes a new cache.
        func updateCache(_ cache: inout CountedNode, subviews: Subviews) {}

        func sizeThatFits(
            proposal: ProposedViewSize,
            subviews: Subviews,
            cache: inout CountedNode
        ) -> CGSize {
            count(.size(proposal), cache)
            return child(subviews).sizeThatFits(proposal)
        }

        func placeSubviews(
            in bounds: CGRect,
            proposal: ProposedViewSize,
            subviews: Subviews,
            cache: inout CountedNode
        ) {
            count(.placement(proposal, in: bounds), cache)
            child(subviews).place(at: bounds.origin, proposal: proposal)
        }

        func explicitAlignment(
            of guide: HorizontalAlignment,
            in bounds: CGRect,
            proposal: ProposedViewSize,
            subviews: Subviews,
            cache: inout CountedNode
        ) -> CGFloat? {
            count(.alignment(.horizontal(guide), proposal, in: bounds), cache)
            return child(subviews).dimensions(in: proposal)[explicit: guide]
                .map { bounds.minX + $0 }
        }

        func explicitAlignment(
            of guide: VerticalAlignment,
            in bounds: CGRect,
            proposal: ProposedViewSize,
            subviews: Subviews,
            cache: inout CountedNode
        ) -> CGFloat? {
            count(.alignment(.vertical(guide), proposal, in: bounds), cache)
            return child(subviews).dimensions(in: proposal)[explicit: guide]
                .map { bounds.minY + $0 }
        }

        /// The one view the layout wraps. `countsLayout` gives each layout
        /// one subview of the body, so any other number is a bug.
        private func child(_ subviews: Subviews) -> LayoutSubview {
            precondition(
                subviews.count == 1,
                "a counting layout of \(view) has \(subviews.count) children"
            )
            return subviews[0]
        }

        private func count(_ question: LayoutQuestion, _ node: CountedNode) {
            MainActor.assumeIsolated {
                counter.countLayout(question, of: view, node: node)
            }
        }
    }
#else
    extension View {
        /// A release build counts nothing.
        public func countsLayout(_: CountsBody) -> Self {
            self
        }
    }
#endif
