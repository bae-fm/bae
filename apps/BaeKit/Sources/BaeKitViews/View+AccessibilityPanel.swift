import BaeKit
import SwiftUI

#if os(macOS)
    import AppKit
#endif

extension View {
    /// Names the view as a group, as the boards' labelled panel is: the
    /// group's box is the whole view, padding included. SwiftUI sizes a
    /// group to the union of its children, which stops at the padding, so a
    /// clear child fills the view.
    public func accessibilityPanel(_ label: Text) -> some View {
        background { PanelFill() }
            .accessibilityElement(children: .contain)
            .accessibilityLabel(label)
    }
}

#if os(macOS)
    /// The clear child that fills a panel, as an AppKit element: once a group
    /// holds an AppKit element, such as a radio's, SwiftUI sizes the group to
    /// the union of its AppKit children alone, so a SwiftUI fill no longer
    /// counts.
    private struct PanelFill: NSViewRepresentable {
        func makeNSView(context: Context) -> FillView { FillView() }

        func updateNSView(_ view: FillView, context: Context) {}

        final class FillView: NSView {
            override func isAccessibilityElement() -> Bool { true }

            override func hitTest(_ point: NSPoint) -> NSView? { nil }
        }
    }
#else
    private struct PanelFill: View {
        @CountsBody(PanelFill.self)
        private var countsBody

        var body: some View {
            Color.clear.accessibilityElement()
                .countsLayout(countsBody)
        }
    }
#endif
