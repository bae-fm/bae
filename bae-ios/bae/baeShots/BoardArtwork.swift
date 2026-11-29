import UIKit

/// The artwork the boards draw for a name that the sample covers lack: a
/// gradient from the name's hue, as the design system's `Artwork` draws it.
enum BoardArtwork {
    /// The PNG bytes of the gradient the boards draw for `name`, as the
    /// image store reads a picture's bytes.
    static func gradient(named name: String) -> Data {
        let side: CGFloat = 600
        let hue = name.utf16.reduce(0) { ($0 * 31 + Int($1)) % 360 }
        let colors = [
            hsl(hue, saturation: 0.42, lightness: 0.52).cgColor,
            hsl(hue + 48, saturation: 0.46, lightness: 0.24).cgColor,
        ]
        let format = UIGraphicsImageRendererFormat()
        format.scale = 1
        let image = UIGraphicsImageRenderer(
            size: CGSize(width: side, height: side),
            format: format
        )
        .image { context in
            guard
                let gradient = CGGradient(
                    colorsSpace: CGColorSpaceCreateDeviceRGB(),
                    colors: colors as CFArray,
                    locations: [0, 1]
                )
            else {
                preconditionFailure("a cover gradient has two colours")
            }
            // From the top left corner to the bottom right one.
            context.cgContext.drawLinearGradient(
                gradient,
                start: .zero,
                end: CGPoint(x: side, y: side),
                options: []
            )
        }
        guard let png = image.pngData() else {
            preconditionFailure("a cover gradient encodes as PNG")
        }
        return png
    }

    /// The colour CSS's `hsl(hue saturation lightness)` names, with the
    /// hue in degrees.
    private static func hsl(
        _ hue: Int,
        saturation: CGFloat,
        lightness: CGFloat
    ) -> UIColor {
        let brightness = lightness + saturation * min(lightness, 1 - lightness)
        return UIColor(
            hue: CGFloat(hue % 360) / 360,
            saturation: brightness == 0 ? 0 : 2 * (1 - lightness / brightness),
            brightness: brightness,
            alpha: 1
        )
    }
}
