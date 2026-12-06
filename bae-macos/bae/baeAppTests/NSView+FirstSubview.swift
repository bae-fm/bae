import AppKit

extension NSView {
    /// The first view of type `Found` in this view's tree, this view first
    /// and each view's subviews in order.
    func firstView<Found: NSView>(ofType type: Found.Type) -> Found? {
        if let found = self as? Found { return found }
        for subview in subviews {
            if let found = subview.firstView(ofType: type) { return found }
        }
        return nil
    }
}
