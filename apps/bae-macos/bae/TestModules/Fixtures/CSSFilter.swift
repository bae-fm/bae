import CoreImage
import CoreImage.CIFilterBuiltins

/// A CSS filter or transform that a board puts on a picture. Each colour
/// filter's result is clamped, as CSS clamps it.
enum CSSFilter {
    case saturate(CGFloat)
    case sepia(CGFloat)
    case brightness(CGFloat)
    case contrast(CGFloat)
    case hueRotate(degrees: CGFloat)
    /// `transform: scaleX(-1)`.
    case mirrored

    /// `picture`, JPEG or PNG bytes, through `filters` in order.
    static func apply(_ filters: [CSSFilter], to picture: Data) throws -> Data {
        // CSS filters work on sRGB values, where Core Image works in linear
        // light unless told otherwise.
        guard let input = CIImage(data: picture),
            let image = filters.reduce(
                Optional(input),
                { image, filter in image.flatMap(filter.applied) }
            ),
            let space = CGColorSpace(name: CGColorSpace.sRGB),
            let jpeg = CIContext(options: [.workingColorSpace: space])
                .jpegRepresentation(of: image, colorSpace: space)
        else { throw CocoaError(.fileReadCorruptFile) }
        return jpeg
    }

    private func applied(to image: CIImage) -> CIImage? {
        switch self {
        case .mirrored:
            return image.oriented(.upMirrored)
        case .contrast(let amount):
            return Self.multiplied(
                image,
                by: Self.diagonal(amount),
                adding: 0.5 - 0.5 * amount
            )
        case .saturate(let amount):
            return Self.multiplied(image, by: Self.saturation(amount))
        case .sepia(let amount):
            return Self.multiplied(image, by: Self.sepiaTone(amount))
        case .brightness(let amount):
            return Self.multiplied(image, by: Self.diagonal(amount))
        case .hueRotate(let degrees):
            return Self.multiplied(image, by: Self.hueRotation(degrees))
        }
    }

    private static func diagonal(_ amount: CGFloat) -> [[CGFloat]] {
        [[amount, 0, 0], [0, amount, 0], [0, 0, amount]]
    }

    /// The colour matrix of CSS's `saturate(amount)`; `grayscale(g)` is
    /// `saturate(1 - g)`.
    private static func saturation(_ amount: CGFloat) -> [[CGFloat]] {
        [
            [
                0.213 + 0.787 * amount, 0.715 - 0.715 * amount,
                0.072 - 0.072 * amount,
            ],
            [
                0.213 - 0.213 * amount, 0.715 + 0.285 * amount,
                0.072 - 0.072 * amount,
            ],
            [
                0.213 - 0.213 * amount, 0.715 - 0.715 * amount,
                0.072 + 0.928 * amount,
            ],
        ]
    }

    /// The colour matrix of CSS's `sepia(amount)`.
    private static func sepiaTone(_ amount: CGFloat) -> [[CGFloat]] {
        let rest = 1 - amount
        return [
            [
                0.393 + 0.607 * rest, 0.769 - 0.769 * rest,
                0.189 - 0.189 * rest,
            ],
            [
                0.349 - 0.349 * rest, 0.686 + 0.314 * rest,
                0.168 - 0.168 * rest,
            ],
            [
                0.272 - 0.272 * rest, 0.534 - 0.534 * rest,
                0.131 + 0.869 * rest,
            ],
        ]
    }

    /// The colour matrix of CSS's `hue-rotate(degrees)`.
    private static func hueRotation(_ degrees: CGFloat) -> [[CGFloat]] {
        let c = cos(degrees * .pi / 180)
        let s = sin(degrees * .pi / 180)
        return [
            [
                0.213 + 0.787 * c - 0.213 * s,
                0.715 - 0.715 * c - 0.715 * s,
                0.072 - 0.072 * c + 0.928 * s,
            ],
            [
                0.213 - 0.213 * c + 0.143 * s,
                0.715 + 0.285 * c + 0.140 * s,
                0.072 - 0.072 * c - 0.283 * s,
            ],
            [
                0.213 - 0.213 * c - 0.787 * s,
                0.715 - 0.715 * c + 0.715 * s,
                0.072 + 0.928 * c + 0.072 * s,
            ],
        ]
    }

    /// `image` with its red, green and blue multiplied by `rows`, `bias`
    /// added to each, and the result clamped.
    private static func multiplied(
        _ image: CIImage,
        by rows: [[CGFloat]],
        adding bias: CGFloat = 0
    ) -> CIImage? {
        let vectors = rows.map { CIVector(x: $0[0], y: $0[1], z: $0[2]) }
        let filter = CIFilter.colorMatrix()
        filter.inputImage = image
        filter.rVector = vectors[0]
        filter.gVector = vectors[1]
        filter.bVector = vectors[2]
        filter.biasVector = CIVector(x: bias, y: bias, z: bias)
        let clamp = CIFilter.colorClamp()
        clamp.inputImage = filter.outputImage
        return clamp.outputImage
    }
}
