import BaeKit
import BaeKitViews
import SwiftUI

/// A scrim over the window with the content in the sheet face. A sheet that
/// sizes itself to the window gives `size`, its size for each window size: the
/// modal's layout asks it at each size the window takes, so a resize of the
/// window reaches no view of the sheet.
public struct MacModal<Content: View>: View {
    @CountsBody(MacModal.self)
    private var countsBody

    let onDismiss: () -> Void
    private let size: (@Sendable (CGSize) -> CGSize)?
    private let content: () -> Content
    @FocusState
    private var focused: Bool

    public init(
        onDismiss: @escaping () -> Void,
        size: (@Sendable (CGSize) -> CGSize)? = nil,
        @ViewBuilder content: @escaping () -> Content
    ) {
        self.onDismiss = onDismiss
        self.size = size
        self.content = content
    }

    public var body: some View {
        ZStack {
            MacScrim()
                .onTapGesture { onDismiss() }
            CenteredSheet(size: size) {
                content()
                    // A sheet that sizes itself fills the size its layout
                    // gives it.
                    .frame(
                        maxWidth: size == nil ? nil : .infinity,
                        maxHeight: size == nil ? nil : .infinity
                    )
                    .sheetFace()
                    .focusable()
                    .focusEffectDisabled()
                    .focused($focused)
                    .onKeyPress(.escape) {
                        onDismiss()
                        return .handled
                    }
                    .onAppear { focused = true }
            }
        }
        .frame(maxWidth: .infinity, maxHeight: .infinity)
        .countsLayout(countsBody)
    }
}

/// Puts its one view at the middle of the space it has. A view that sizes
/// itself to the window gets `size` of that space; any other gets the whole
/// space as its proposal. It reads the window's size in the layout pass, where
/// no view's body runs again.
private struct CenteredSheet: Layout {
    let size: (@Sendable (CGSize) -> CGSize)?

    func sizeThatFits(
        proposal: ProposedViewSize,
        subviews: Subviews,
        cache: inout ()
    ) -> CGSize {
        proposal.replacingUnspecifiedDimensions()
    }

    func placeSubviews(
        in bounds: CGRect,
        proposal: ProposedViewSize,
        subviews: Subviews,
        cache: inout ()
    ) {
        let offered = size?(bounds.size) ?? bounds.size
        for subview in subviews {
            subview.place(
                at: CGPoint(x: bounds.midX, y: bounds.midY),
                anchor: .center,
                proposal: ProposedViewSize(offered)
            )
        }
    }
}
