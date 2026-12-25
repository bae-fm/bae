import BaeKit

#if canImport(AppKit)
    import AppKit
    import SwiftUI

    /// Where a menu opens. From right to left its place is the mirror of its
    /// place from left to right.
    enum MacMenuPlacement {
        /// Under the anchor, their leading edges together.
        case below(anchor: NSRect)
        /// Under the anchor, their trailing edges together, as a field opens
        /// the menu of the pop-up at its end.
        case underTrailing(anchor: NSRect)
        /// Over the anchor as a pop-up opens: the line `chosen` on the
        /// anchor's line, the words of its lines over the anchor's value.
        case over(anchor: NSRect, chosen: Int?)
        /// Its top leading corner at a point, as a context menu opens.
        case at(NSPoint)

        /// The anchor a menu opens under, which it flips above when the
        /// screen has no room below.
        var anchorBelow: NSRect? {
            switch self {
            case .below(let rect), .underTrailing(let rect): rect
            case .over, .at: nil
            }
        }

        /// The anchor's centre, or the point itself: the menu opens on the
        /// display that shows it, and from right to left mirrors about it.
        var centre: NSPoint {
            switch self {
            case .below(let rect), .underTrailing(let rect), .over(let rect, _):
                NSPoint(x: rect.midX, y: rect.midY)
            case .at(let point): point
            }
        }

        /// The index of the frame that shows the point the menu opens from,
        /// whatever display the pointer is on.
        func displayIndex(in frames: [NSRect]) -> Int? {
            frames.firstIndex { $0.contains(centre) }
        }
    }

    /// What a menu takes from where it opens: the tone and accent it draws
    /// in, its layout direction, the clock it measures the pointer's rest on,
    /// and what the view that opens it installs on its content (`HostedWork`).
    /// Code that draws with AppKit opens a menu from no SwiftUI view, and its
    /// menus install nothing and measure on the device's clock.
    struct MacMenuOrigin {
        let appearance: HostedAppearance
        let layoutDirection: LayoutDirection
        let clock: DebounceClock
        let hosting: @MainActor (AnyView) -> AnyView

        init(
            appearance: HostedAppearance,
            layoutDirection: LayoutDirection,
            clock: DebounceClock,
            hosting: @escaping @MainActor (AnyView) -> AnyView
        ) {
            self.appearance = appearance
            self.layoutDirection = layoutDirection
            self.clock = clock
            self.hosting = hosting
        }
    }

    extension MacMenuSession {
        /// The face's frame on a display with `visible` as its visible
        /// frame, its corner on whole points, with the tallest face that
        /// display allows.
        static func face(
            _ fullSize: NSSize,
            placement: MacMenuPlacement,
            entries: [MacMenuEntry],
            visible: NSRect,
            layoutDirection: LayoutDirection
        ) -> (face: NSRect, tallest: CGFloat) {
            func originFor(height: CGFloat) -> NSPoint {
                switch placement {
                case .below(let rect):
                    return NSPoint(x: rect.minX, y: rect.minY - 2 - height)
                case .underTrailing(let rect):
                    return NSPoint(
                        x: rect.maxX - fullSize.width,
                        y: rect.minY - ThemeSpace.inline - height
                    )
                case .over(let rect, let chosen):
                    let frames = MacMenuMetrics.frames(
                        of: entries,
                        width: fullSize.width
                    )
                    let down = chosen.map { frames[$0].midY } ?? 0
                    return NSPoint(
                        x: rect.minX - MacMenuMetrics.wordsInset,
                        y: rect.midY + down - height
                    )
                case .at(let point):
                    return NSPoint(x: point.x, y: point.y - height)
                }
            }
            var size = fullSize
            let tallest = MacMenuMetrics.tallestFace(onScreenOf: visible.height)
            size.height = MacMenuMetrics.faceHeight(
                of: entries,
                tallest: tallest
            )
            var origin = originFor(height: size.height)
            if layoutDirection == .rightToLeft {
                origin.x = 2 * placement.centre.x - origin.x - size.width
            }
            // Flip above the anchor, or up from the point, when there is no
            // room below.
            if origin.y < visible.minY, let rect = placement.anchorBelow {
                let above = rect.maxY + 2
                if above + size.height <= visible.maxY { origin.y = above }
            }
            else if origin.y < visible.minY, case .at(let point) = placement {
                origin.y = point.y
            }
            let face = kept(NSRect(origin: origin, size: size), on: visible)
            return (face, tallest)
        }

        /// `face` moved inside the screen's `visible` frame, its corner on
        /// whole points.
        static func kept(_ face: NSRect, on visible: NSRect) -> NSRect {
            let margin = MacMenuMetrics.screenMargin
            var origin = face.origin
            origin.x = min(origin.x, visible.maxX - face.width - margin)
            origin.x = max(origin.x, visible.minX + margin)
            origin.y = min(origin.y, visible.maxY - face.height - margin)
            origin.y = max(origin.y, visible.minY + margin)
            // AppKit puts a window on whole points and widens it to cover a
            // half point, which would make the panel wider than its face.
            origin.x = origin.x.rounded()
            origin.y = origin.y.rounded()
            return NSRect(origin: origin, size: face.size)
        }
    }
#endif
