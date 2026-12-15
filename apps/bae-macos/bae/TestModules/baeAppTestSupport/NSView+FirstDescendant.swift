import AppKit

extension NSView {
    /// The first view of type `View` in this view's tree, this view first and
    /// each view's subviews in order.
    public func firstDescendant<View: NSView>(ofType type: View.Type) -> View? {
        if let view = self as? View {
            return view
        }
        for subview in subviews {
            if let view = subview.firstDescendant(ofType: type) {
                return view
            }
        }
        return nil
    }
}
