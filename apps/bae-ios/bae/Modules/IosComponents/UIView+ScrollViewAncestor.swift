import UIKit

extension UIView {
    /// The nearest scroll view this view is in, or nil outside one.
    var scrollViewAncestor: UIScrollView? {
        var ancestor = superview
        while let view = ancestor {
            if let scroll = view as? UIScrollView { return scroll }
            ancestor = view.superview
        }
        return nil
    }
}
