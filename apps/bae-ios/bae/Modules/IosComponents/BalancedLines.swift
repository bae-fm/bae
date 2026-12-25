import BaeKit
import BaeKitViews
import SwiftUI

/// `text` in `role` at the text size `size`, wrapped balanced, as the design
/// system's `text-wrap: balance` does: the text takes as many lines as it
/// needs at the width offered, at the narrowest width that keeps that number
/// of lines, so its last line does not hold one word alone under full ones.
/// That width is no less than the longest word's, or than the width offered
/// where the word is wider: a narrower line breaks the word, and often adds no
/// line. With `isHeader`, VoiceOver reads the text as a heading.
@MainActor
func balancedText(
    _ text: String,
    role: ThemeText,
    at size: DynamicTypeSize,
    isHeader: Bool
) -> some View {
    BalancedLines(longestWordWidth: RoleWords(text: text, role: role).longestWordWidth(at: size)) {
        Text(verbatim: text)
            .themeText(role)
            .accessibilityAddTraits(isHeader ? .isHeader : [])
            .dynamicTypeSize(size)
    }
}

/// Wraps its one text balanced, on lines no narrower than `longestWordWidth`
/// or the width offered (`balancedText`).
private struct BalancedLines: GuidelessLayout {
    let longestWordWidth: CGFloat

    func sizeThatFits(proposal: ProposedViewSize, subviews: Subviews, cache _: inout ()) -> CGSize {
        guard let text = subviews.first else { return .zero }
        return text.sizeThatFits(balanced(text, in: proposal))
    }

    func placeSubviews(
        in bounds: CGRect,
        proposal: ProposedViewSize,
        subviews: Subviews,
        cache _: inout ()
    ) {
        guard let text = subviews.first else { return }
        text.place(
            at: CGPoint(x: bounds.midX, y: bounds.minY),
            anchor: .top,
            proposal: balanced(text, in: proposal)
        )
    }

    /// The proposal of the narrowest width, to the point and no less than
    /// the longest word's, at which `text` is no taller than at the width
    /// `proposal` offers.
    private func balanced(_ text: LayoutSubview, in proposal: ProposedViewSize) -> ProposedViewSize
    {
        guard let offered = proposal.width, offered.isFinite, offered > 0 else { return proposal }
        let height = text.sizeThatFits(ProposedViewSize(width: offered, height: nil)).height
        var tooNarrow = min(longestWordWidth, offered)
        var fits = offered
        while fits - tooNarrow > 1 {
            let width = (tooNarrow + fits) / 2
            if text.sizeThatFits(ProposedViewSize(width: width, height: nil)).height > height {
                tooNarrow = width
            }
            else {
                fits = width
            }
        }
        return ProposedViewSize(width: fits, height: nil)
    }
}
