# MacWindow

The window has continuous corners and a thin highlight along its inner edge. AppKit places the window buttons 9 pt from the top and left. The content extends under the title bar. It is as wide as its place unless `width` is given, and 240 pt tall unless `height` is given. A `MacSheet` with `overlay` inside is attached to it, as `MacSheet`'s preview shows one.

**In the code:** macOS: AppKit's `NSWindow`, which the shots draw a component's sheet in; the app has no view of its own for it.
