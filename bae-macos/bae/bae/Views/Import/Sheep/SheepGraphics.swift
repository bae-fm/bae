import AppKit
import SwiftUI

/// The operations the sheep's painter draws with, on a Core Graphics context in
/// the drawing's units, y down. The sheep's view draws in its own pass, so no
/// SwiftUI canvas is involved.
struct SheepGraphics {
    let cg: CGContext
    /// The accent the person chose, which SwiftUI's environment holds and a
    /// native view's drawing does not.
    let accent: Color
    /// The product of the opacities of the parts the drawing is inside; each
    /// scope sets it on the context.
    private(set) var opacity: CGFloat = 1

    init(_ cg: CGContext, accent: Color) {
        self.cg = cg
        self.accent = accent
    }

    /// A move of the drawing's axes.
    enum Step {
        case translate(x: Double, y: Double)
        /// Turns clockwise on the screen, in degrees.
        case turn(Double)
        case scale(x: Double, y: Double)
    }

    /// Runs `body` in a copy placed by `steps`, in order, and drawn at
    /// `opacity` times the opacity here; the context's state is as it was
    /// afterwards.
    func scoped(
        opacity: CGFloat = 1,
        _ steps: [Step] = [],
        _ body: (SheepGraphics) -> Void
    ) {
        cg.saveGState()
        defer { cg.restoreGState() }
        var inner = self
        inner.opacity = self.opacity * opacity
        for step in steps {
            switch step {
            case .translate(let x, let y): cg.translateBy(x: x, y: y)
            // The context's y runs down, so a positive angle turns clockwise.
            case .turn(let degrees): cg.rotate(by: degrees * .pi / 180)
            case .scale(let x, let y): cg.scaleBy(x: x, y: y)
            }
        }
        cg.setAlpha(inner.opacity)
        body(inner)
    }

    /// Runs `body` into a layer that the context composites as one image once
    /// `body` ends, at the opacity here. `body` may set a blend mode, which
    /// then applies to what it draws next within the layer.
    func layer(_ body: (SheepGraphics) -> Void) {
        cg.saveGState()
        defer { cg.restoreGState() }
        cg.setAlpha(opacity)
        cg.beginTransparencyLayer(auxiliaryInfo: nil)
        cg.setAlpha(1)
        var inner = self
        inner.opacity = 1
        body(inner)
        cg.endTransparencyLayer()
    }

    func fill(_ path: Path, _ color: Color, evenOdd: Bool = false) {
        cg.addPath(path.cgPath)
        cg.setFillColor(NSColor(color).cgColor)
        cg.fillPath(using: evenOdd ? .evenOdd : .winding)
    }

    /// `path` outlined `width` wide, round at the ends and corners.
    func stroke(_ path: Path, _ color: Color, width: CGFloat) {
        cg.addPath(path.cgPath)
        cg.setStrokeColor(NSColor(color).cgColor)
        cg.setLineWidth(width)
        cg.setLineCap(.round)
        cg.setLineJoin(.round)
        cg.strokePath()
    }

    /// The part of the sheep `art` names, at the drawing's origin. With
    /// `keepingOnlyWhatItCovers` the part draws nothing: it keeps what is
    /// under it where the part is opaque and clears the rest.
    func draw(_ art: SheepArt, keepingOnlyWhatItCovers: Bool = false) {
        guard let image = NSImage(named: art.assetName) else {
            preconditionFailure("The sheep's part \(art.assetName) is missing")
        }
        NSGraphicsContext.saveGraphicsState()
        defer { NSGraphicsContext.restoreGraphicsState() }
        NSGraphicsContext.current = NSGraphicsContext(
            cgContext: cg,
            flipped: true
        )
        image.draw(
            in: CGRect(origin: .zero, size: SheepArt.box),
            from: .zero,
            operation: keepingOnlyWhatItCovers ? .destinationIn : .sourceOver,
            fraction: 1,
            respectFlipped: true,
            hints: nil
        )
    }
}
