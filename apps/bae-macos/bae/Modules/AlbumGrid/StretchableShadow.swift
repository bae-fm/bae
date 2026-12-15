import AppKit
import BaeKit
import BaeKitViews
import MacComponents

/// A shadow as one picture that stretches to any face: a rounded face with
/// the board's shadow under it, drawn once for each colour and scale, whose
/// middle stretches across the face's sides (`contentsCenter`) while its
/// corners keep their size. A layer that shows it follows the face's bounds
/// on every frame of a bounds animation, which the render server draws.
struct StretchableShadow: Hashable {
    /// The face's corner radius.
    let radius: CGFloat
    /// The board's `box-shadow`: its blur and its distance below the face.
    let blur: CGFloat
    let y: CGFloat
    /// Whether the picture leaves the face clear, so that only the shadow
    /// outside it shows; otherwise the face is filled in the page's colour.
    let clearsFace: Bool

    /// The shadow of a grid card's cover.
    static let tile = StretchableShadow(
        radius: ThemeRadius.cover,
        blur: Artwork.Shadow.tile.metrics.blur,
        y: Artwork.Shadow.tile.metrics.y,
        clearsFace: false
    )

    /// The shadow of the album detail's panel (0 18px 28px on the board),
    /// outside the panel only: a detail that fades shows no shadow through
    /// its panel.
    static let panel = StretchableShadow(
        radius: ThemeRadius.panel,
        blur: ThemeShadow.panelBlur,
        y: ThemeShadow.panelOffset,
        clearsFace: true
    )

    /// How far the shadow reaches past the face on its widest side.
    var room: CGFloat {
        ShadowedFace.shadowRoom(blur: blur, offset: y)
    }

    /// The side of the face the picture draws: wide enough that past its
    /// corners and the shadow's offset, each side's shadow is the same all
    /// along, so that its middle stretches with no seam.
    private var face: CGFloat { 2 * (radius + room) + 2 }

    /// The picture, and the part of it that stretches, in the picture's unit
    /// square.
    struct Picture {
        let image: CGImage
        let center: CGRect
    }

    private struct Key: Hashable {
        // periphery:ignore - read by the synthesized Hashable conformance
        let shadow: StretchableShadow
        let page: CGColor
        let color: CGColor
        let scale: CGFloat
    }

    @MainActor
    private static var drawn: [Key: Picture] = [:]

    /// The picture for a page of colour `page` and a shadow of colour
    /// `color`, at `scale` pixels per point.
    @MainActor
    func picture(page: CGColor, color: CGColor, scale: CGFloat) -> Picture {
        let key = Key(shadow: self, page: page, color: color, scale: scale)
        if let known = Self.drawn[key] { return known }
        let picture = draw(key)
        Self.drawn[key] = picture
        return picture
    }

    /// The frame of a layer that shows the picture around a face at
    /// `face`.
    func frame(around face: CGRect) -> CGRect {
        face.insetBy(dx: -room, dy: -room)
    }

    private func draw(_ key: Key) -> Picture {
        let side = face + 2 * room
        let pixels = Int((side * key.scale).rounded(.up))
        guard let space = CGColorSpace(name: CGColorSpace.sRGB),
            let context = CGContext(
                data: nil,
                width: pixels,
                height: pixels,
                bitsPerComponent: 8,
                bytesPerRow: 0,
                space: space,
                bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue
            )
        else {
            preconditionFailure("an sRGB bitmap context of \(pixels) pixels")
        }
        context.scaleBy(x: key.scale, y: key.scale)
        let path = CGPath(
            roundedRect: CGRect(x: room, y: room, width: face, height: face),
            cornerWidth: radius,
            cornerHeight: radius,
            transform: nil
        )
        // A shadow's offset and blur are in the context's pixels, which no
        // scale changes. A CSS blur of B is a Gaussian of deviation B / 2,
        // which a blur of B in Core Graphics draws. The context's y runs up,
        // so the shadow falls to lower y.
        context.saveGState()
        context.setShadow(
            offset: CGSize(width: 0, height: -y * key.scale),
            blur: blur * key.scale,
            color: key.color
        )
        context.setFillColor(key.page)
        context.addPath(path)
        context.fillPath()
        context.restoreGState()
        if clearsFace {
            context.setBlendMode(.clear)
            context.addPath(path)
            context.fillPath()
        }
        guard let image = context.makeImage() else {
            preconditionFailure("a bitmap context makes no image")
        }
        // The middle point of each side stretches.
        let middle = (side / 2 - 0.5) / side
        return Picture(
            image: image,
            center: CGRect(
                x: middle,
                y: middle,
                width: 1 / side,
                height: 1 / side
            )
        )
    }
}
