import SwiftUI

/// A screen's scrolling content under a header, from the top: the views of
/// `content`, the last of which is offered the height the scroll view shows
/// under the views above it, which content that fills the screen takes
/// (`iosFillsScreen()`). The column reads the scroll view's height in layout,
/// so a resize lays the column out again and runs no view's body. Like a
/// stack, the column is a layout and no view of its own. A screen with no
/// header over its scrolling content marks it with `iosFillsScrollView()`
/// instead, which asks the content no more questions.
public func iosScreenColumn(
    @ViewBuilder content: () -> some View
) -> some View {
    FillsBelowLayout {
        // As tall as the scroll view shows, which the layout reads.
        Color.clear.containerRelativeFrame(.vertical)
        content()
    }
    .environment(\.iosScreenFill, .column)
}

/// Stacks its views after the first at its leading edge, and offers the last
/// the height the first reports less the views above it; the last takes that
/// height or its own, whichever it asks for, and its own height when that is
/// taller. The first view reports the scroll view's height and draws nothing.
private struct FillsBelowLayout: Layout {
    /// Whether the last view was taller than the height left in the last
    /// pass. It decides which question the layout asks the last view first,
    /// so that a pass asks a view as tall as last time one question.
    struct Cache {
        var lastWasTaller = false
    }

    func makeCache(subviews: Subviews) -> Cache { Cache() }

    func updateCache(_ cache: inout Cache, subviews: Subviews) {}

    func sizeThatFits(
        proposal: ProposedViewSize,
        subviews: Subviews,
        cache: inout Cache
    ) -> CGSize {
        arrange(width: proposal.width, subviews, &cache).size
    }

    func placeSubviews(
        in bounds: CGRect,
        proposal: ProposedViewSize,
        subviews: Subviews,
        cache: inout Cache
    ) {
        let arrangement = arrange(width: bounds.width, subviews, &cache)
        for (subview, placed) in zip(subviews, arrangement.placed) {
            subview.place(
                at: CGPoint(x: bounds.minX, y: bounds.minY + placed.y),
                proposal: placed.proposal
            )
        }
    }

    private struct Placed {
        let y: CGFloat
        let proposal: ProposedViewSize
    }

    private func arrange(
        width: CGFloat?,
        _ subviews: Subviews,
        _ cache: inout Cache
    ) -> (size: CGSize, placed: [Placed]) {
        guard let viewport = subviews.first else { return (.zero, []) }
        let shown =
            viewport.sizeThatFits(ProposedViewSize(width: 0, height: nil))
            .height
        var placed = [
            Placed(y: 0, proposal: ProposedViewSize(width: 0, height: shown))
        ]
        let stacked = subviews.dropFirst()
        var y: CGFloat = 0
        var widest: CGFloat = 0
        for (index, subview) in zip(stacked.indices, stacked) {
            let (size, proposal) =
                index == stacked.indices.last
                ? last(subview, width: width, left: shown - y, &cache)
                : own(subview, width: width)
            placed.append(Placed(y: y, proposal: proposal))
            y += size.height
            widest = max(widest, size.width)
        }
        return (CGSize(width: width ?? widest, height: y), placed)
    }

    /// A view's own size at `width`, and the proposal that gives it.
    private func own(
        _ subview: LayoutSubview,
        width: CGFloat?
    ) -> (CGSize, ProposedViewSize) {
        let proposal = ProposedViewSize(width: width, height: nil)
        return (subview.sizeThatFits(proposal), proposal)
    }

    /// The last view's size and proposal: the height `left` when the view
    /// takes it or less, else its own height. A view shorter than `left`
    /// answers the offer of `left` with its own height, and a view that
    /// fills answers with `left`, so the offer comes first, unless the view
    /// was taller in the last pass. A view's answer of `left` or more may
    /// squeeze it, so the layout then asks its own height too.
    private func last(
        _ subview: LayoutSubview,
        width: CGFloat?,
        left: CGFloat,
        _ cache: inout Cache
    ) -> (CGSize, ProposedViewSize) {
        let offer = ProposedViewSize(width: width, height: max(0, left))
        var offered: CGSize?
        if !cache.lastWasTaller {
            let answer = subview.sizeThatFits(offer)
            if answer.height < left { return (answer, offer) }
            offered = answer
        }
        let (size, proposal) = own(subview, width: width)
        cache.lastWasTaller = size.height > left
        if cache.lastWasTaller { return (size, proposal) }
        return (offered ?? subview.sizeThatFits(offer), offer)
    }
}

/// What gives content that fills the screen its height.
private enum IosScreenFill {
    /// The screen's scroll view, under no header: the content takes the
    /// scroll view's height.
    case scrollView
    /// An `iosScreenColumn`, which offers the content the height left under
    /// the views above it.
    case column
}

extension EnvironmentValues {
    /// What gives content that fills the screen its height, nil outside a
    /// screen's scrolling content, as in a sheet.
    @Entry
    fileprivate var iosScreenFill: IosScreenFill?
}

extension View {
    /// Mark this view, a screen's scroll view or its content, as content
    /// under no header, which content that fills the screen fills.
    public func iosFillsScrollView() -> some View {
        environment(\.iosScreenFill, .scrollView)
    }

    /// Take the height left of the screen under its bar and header, centring
    /// the content in it, as a notice that fills an empty or failed screen,
    /// in a scroll view marked `iosFillsScrollView()` or in an
    /// `iosScreenColumn`. Elsewhere, as in a sheet, the content takes its
    /// own height.
    public func iosFillsScreen() -> some View {
        modifier(IosFillsScreen())
    }
}

/// Takes the screen's height by layout, so a resize runs no body of the
/// views it fills.
private struct IosFillsScreen: ViewModifier {
    @Environment(\.iosScreenFill)
    private var fill

    func body(content: Content) -> some View {
        switch fill {
        case .scrollView:
            // The clear view takes the scroll view's height, so the stack is
            // at least that tall.
            ZStack {
                Color.clear.containerRelativeFrame(.vertical)
                content
            }
            .frame(maxWidth: .infinity)
        case .column:
            content.frame(maxWidth: .infinity, maxHeight: .infinity)
        case nil:
            content.frame(maxWidth: .infinity)
        }
    }
}
