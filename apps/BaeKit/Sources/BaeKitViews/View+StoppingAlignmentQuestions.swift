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

/// Gives each view it wraps the proposal and the place it gets, and no
/// alignment guide. It wraps one view in the usual case, none when its content
/// is empty, and several, which it lays over one another, when its content is a
/// group.
private struct UnguidedLayout: GuidelessLayout {
    func sizeThatFits(
        proposal: ProposedViewSize,
        subviews: Subviews,
        cache: inout ()
    ) -> CGSize {
        subviews.reduce(.zero) { size, subview in
            let next = subview.sizeThatFits(proposal)
            return CGSize(
                width: max(size.width, next.width),
                height: max(size.height, next.height)
            )
        }
    }

    func placeSubviews(
        in bounds: CGRect,
        proposal: ProposedViewSize,
        subviews: Subviews,
        cache: inout ()
    ) {
        for subview in subviews {
            subview.place(at: bounds.origin, proposal: proposal)
        }
    }
}
