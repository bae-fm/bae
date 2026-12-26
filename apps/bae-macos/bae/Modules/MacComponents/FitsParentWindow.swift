import AppKit
import SwiftUI

/// How far below the top of its window a sheet hangs.
private let sheetHang: CGFloat = 36

extension View {
    /// Keeps the sheet this view fills no taller than its window's height less
    /// where the sheet hangs.
    public func fitsParentWindow() -> some View {
        modifier(FitsParentWindow())
    }
}

/// Keeps a sheet no taller than its window's height less where the sheet
/// hangs, so a taller step scrolls its form. This sets no limit before AppKit
/// has attached the sheet to a window. Only SwiftUI's layout engine sees the
/// window's height, so a resize of the window runs no view code. macOS 27
/// itself keeps a sheet 36 points inside its window at the top and at the
/// bottom, a tighter limit than this one.
private struct FitsParentWindow: ViewModifier {
    func body(content: Content) -> some View {
        CappedAtIdealHeight {
            content
            SheetRoom()
        }
    }
}

/// Lays out its first view no taller than the ideal height of its second,
/// which it places at no size.
private struct CappedAtIdealHeight: Layout {
    func sizeThatFits(
        proposal: ProposedViewSize,
        subviews: Subviews,
        cache: inout ()
    ) -> CGSize {
        let cap = subviews[1].sizeThatFits(.unspecified).height
        var size = subviews[0]
            .sizeThatFits(
                ProposedViewSize(
                    width: proposal.width,
                    height: proposal.height.map { min($0, cap) }
                )
            )
        size.height = min(size.height, cap)
        return size
    }

    func placeSubviews(
        in bounds: CGRect,
        proposal: ProposedViewSize,
        subviews: Subviews,
        cache: inout ()
    ) {
        subviews[0]
            .place(
                at: bounds.origin,
                proposal: ProposedViewSize(bounds.size)
            )
        subviews[1].place(at: bounds.origin, proposal: .zero)
    }
}

/// Takes the height it is offered. Its ideal height is the room under the
/// place where the sheet hangs: the height of the window at the bottom of the
/// sheets less `sheetHang`, and no limit before AppKit shows the sheet. It
/// asks SwiftUI to lay out again each time that window resizes.
struct SheetRoom: NSViewRepresentable {
    func makeNSView(context: Context) -> RoomView {
        let view = RoomView()
        view.isHidden = true
        return view
    }

    func updateNSView(_ view: RoomView, context: Context) {}

    func sizeThatFits(
        _ proposal: ProposedViewSize,
        nsView: RoomView,
        context: Context
    ) -> CGSize? {
        CGSize(width: 0, height: proposal.height ?? nsView.room)
    }

    final class RoomView: NSView {
        private(set) var room = CGFloat.infinity
        private var rootWatch: SheetRootWatch?

        override func viewDidMoveToWindow() {
            super.viewDidMoveToWindow()
            rootWatch = nil
            guard let window else { return }
            rootWatch = SheetRootWatch(of: window) { [weak self] root in
                self?.room = root.frame.height - sheetHang
                self?.invalidateIntrinsicContentSize()
            }
        }
    }
}
