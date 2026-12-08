import AppKit
import BaeKit

/// The cover's shadow as one picture that stretches to any cover: a rounded
/// face in the page's colour with the board's shadow under it, drawn once for
/// each colour and scale, whose middle stretches across the cover's sides
/// (`contentsCenter`) while its corners keep their size.
@MainActor
enum AlbumCardShadow {
    /// How far the shadow reaches past the cover on its widest side.
    static let room = ShadowedFace.shadowRoom(
        blur: metrics.blur,
        offset: metrics.y
    )

    /// The board's `box-shadow` of a grid card's cover: its blur and its
    /// distance below the cover.
    private static let metrics = Artwork.Shadow.tile.metrics

    /// The side of the face the picture draws: wide enough that past its
    /// corners and the shadow's offset, each side's shadow is the same all
    /// along, so that its middle stretches with no seam.
    private static let face = 2 * (ThemeRadius.cover + room) + 2

    /// The picture, and the part of it that stretches, in the picture's unit
    /// square.
    struct Picture {
        let image: CGImage
        let center: CGRect
    }

    private struct Key: Hashable {
        let page: CGColor
        let shadow: CGColor
        let scale: CGFloat
    }

    private static var drawn: [Key: Picture] = [:]

    /// The picture for a page of colour `page` at `scale` pixels per point.
    static func picture(page: CGColor, shadow: CGColor, scale: CGFloat)
        -> Picture
    {
        let key = Key(page: page, shadow: shadow, scale: scale)
        if let known = drawn[key] { return known }
        let picture = draw(key)
        drawn[key] = picture
        return picture
    }

    private static func draw(_ key: Key) -> Picture {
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
        // A shadow's offset and blur are in the context's pixels, which no
        // scale changes. A CSS blur of B is a Gaussian of deviation B / 2,
        // which a blur of B in Core Graphics draws. The context's y runs up,
        // so the shadow falls to lower y.
        context.setShadow(
            offset: CGSize(
                width: 0,
                height: -metrics.y * key.scale
            ),
            blur: metrics.blur * key.scale,
            color: key.shadow
        )
        context.setFillColor(key.page)
        context.addPath(
            CGPath(
                roundedRect: CGRect(
                    x: room,
                    y: room,
                    width: face,
                    height: face
                ),
                cornerWidth: ThemeRadius.cover,
                cornerHeight: ThemeRadius.cover,
                transform: nil
            )
        )
        context.fillPath()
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
