#if canImport(AppKit)
    import AppKit

    extension NSScrollView {
        /// Scroll so that `y` of the document is at the view's top, or as near to
        /// it as the document and the view's insets allow.
        public func scrollVertically(to y: CGFloat) {
            var bounds = contentView.bounds
            bounds.origin.y = y
            let origin = contentView.constrainBoundsRect(bounds).origin
            guard origin != contentView.bounds.origin else { return }
            contentView.scroll(to: origin)
            reflectScrolledClipView(contentView)
        }
    }
#endif
