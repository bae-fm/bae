import SwiftUI

extension View {
    /// This view with no alignment guide of its own. A stack or a frame above
    /// asks a view for its explicit guides, and the view asks every view in it
    /// in turn; this view answers none without asking, so they are aligned by
    /// their frames alone. Use it only where nothing above aligns by a guide a
    /// view inside sets, such as a text's baseline.
    public func stoppingAlignmentQuestions() -> some View {
        UnguidedLayout { self }
    }
}

/// Gives its one view the proposal and the place it gets, and no alignment
/// guide.
private struct UnguidedLayout: Layout {
    func sizeThatFits(
        proposal: ProposedViewSize,
        subviews: Subviews,
        cache: inout ()
    ) -> CGSize {
        only(subviews).sizeThatFits(proposal)
    }

    func placeSubviews(
        in bounds: CGRect,
        proposal: ProposedViewSize,
        subviews: Subviews,
        cache: inout ()
    ) {
        only(subviews).place(at: bounds.origin, proposal: proposal)
    }

    func explicitAlignment(
        of guide: HorizontalAlignment,
        in bounds: CGRect,
        proposal: ProposedViewSize,
        subviews: Subviews,
        cache: inout ()
    ) -> CGFloat? {
        nil
    }

    func explicitAlignment(
        of guide: VerticalAlignment,
        in bounds: CGRect,
        proposal: ProposedViewSize,
        subviews: Subviews,
        cache: inout ()
    ) -> CGFloat? {
        nil
    }

    /// The one view the layout wraps.
    private func only(_ subviews: Subviews) -> LayoutSubview {
        precondition(
            subviews.count == 1,
            "a layout without guides has \(subviews.count) views"
        )
        return subviews[0]
    }
}
