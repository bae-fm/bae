import CoreImage
import CoreImage.CIFilterBuiltins
import Foundation

/// Another picture of a person, as the design system's `PictureTile` draws it
/// for the variant the boards give a tile: variant 1 is the person's picture,
/// and 2 to 9 filter it. The `id` names the person, the variant and the tile's
/// place, so a scene's image store can answer it.
public struct BoardPictureVariant {
    public let person: String
    private let variant: Int
    private let place: Int

    private static let mark = "/variant/"

    /// The picture at `position` of the tiles a pictures screen draws, counted
    /// from 0: each section starts three positions after the one before it.
    public init(person: String, position: Int, place: Int) {
        let variants = [1, 2, 9, 4, 5, 6, 7, 3, 8]
        self.init(
            person: person,
            variant: variants[position % variants.count],
            place: place
        )
    }

    public init(person: String, variant: Int, place: Int = 1) {
        self.person = person
        self.variant = variant
        self.place = place
    }

    /// The picture of `person` that a source shows at `address`, whose last two
    /// parts are the source's name and the picture's number
    /// (`…/commons/1.png`): the variant the board draws at its tile. The kept
    /// pictures take the screen's first section, then Wikimedia Commons, whose
    /// name is `commons`, then the other source. Only a kept picture is ever
    /// unfiltered.
    public init?(person: String, address: String, commons: String) {
        let parts = address.split(separator: "/")
        guard let number = parts.last?.split(separator: ".").first,
            let place = Int(number),
            let source = parts.dropLast().last
        else { return nil }
        let section = source == commons ? 1 : 2
        let tile = Self(
            person: person,
            position: section * 3 + place - 1,
            place: place
        )
        self.init(
            person: person,
            variant: tile.variant == 1 ? 2 : tile.variant,
            place: place
        )
    }

    public init?(id: String) {
        guard let range = id.range(of: Self.mark) else { return nil }
        let numbers = id[range.upperBound...].split(separator: "/")
            .compactMap { Int($0) }
        guard numbers.count == 2 else { return nil }
        self.init(
            person: String(id[..<range.lowerBound]),
            variant: numbers[0],
            place: numbers[1]
        )
    }

    public var id: String { "\(person)\(Self.mark)\(variant)/\(place)" }

    /// This variant of `picture`, the person's picture as JPEG bytes.
    public func data(of picture: Data) throws -> Data {
        guard variant != 1 else { return picture }
        return try CSSFilter.apply(filters(), to: picture)
    }

    /// The CSS the design system's `bae-picvar-<variant>` puts on the picture.
    private func filters() throws -> [CSSFilter] {
        switch variant {
        case 2: [.saturate(0), .contrast(1.1)]
        case 3: [.sepia(0.35)]
        case 4: [.mirrored, .brightness(0.85)]
        case 5: [.saturate(0), .brightness(0.8), .contrast(1.3)]
        case 6: [.saturate(1.4)]
        case 7: [.sepia(0.7), .contrast(0.9)]
        case 8: [.mirrored, .saturate(0.4)]
        case 9: [.hueRotate(degrees: -20), .saturate(1.2), .brightness(1.05)]
        default: throw CocoaError(.featureUnsupported)
        }
    }
}

/// A CSS filter or transform that a board puts on a picture. Each colour
/// filter's result is clamped, as CSS clamps it.
private enum CSSFilter {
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
