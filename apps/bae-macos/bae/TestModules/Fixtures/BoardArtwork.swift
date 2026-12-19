import AppKit
import BaeKit
import CoreImage.CIFilterBuiltins
import CryptoKit
import Foundation

@testable import BoardScan
@testable import MacComponents
@testable import MacServices

/// The artwork shared by the board and the native screenshot fixtures.
final class BoardArtwork {
    private static let bundle = Bundle(for: BoardArtwork.self)

    private static func requireURL(_ name: String, extension ext: String) throws
        -> URL
    {
        guard
            let file = bundle.url(
                forResource: name,
                withExtension: ext,
                subdirectory: "Artwork"
            )
        else {
            throw CocoaError(
                .fileNoSuchFile,
                userInfo: [
                    NSFilePathErrorKey: bundle.bundlePath + "/Artwork/" + name
                        + "." + ext
                ]
            )
        }
        return file
    }

    private static let titles = Result {
        let catalog = try Data(
            contentsOf: requireURL("titles", extension: "json")
        )
        return try JSONDecoder().decode(Set<String>.self, from: catalog)
    }

    /// A named board picture comes from the catalog. The board draws other names as gradients.
    private static func bundledURL(named name: String) throws -> URL? {
        guard try titles.get().contains(name) else { return nil }
        return try requireURL(name, extension: "jpg")
    }

    /// The picture of the set that the boards draw for a person.
    static func personData(named name: String) throws -> Data {
        try data(
            named: BoardScan.personPicture(named: name, in: titles.get())
        )
    }

    /// The picture of the set that a scan or a catalog image named `name` of
    /// `album` draws, as the design system's gallery draws it.
    static func scanData(named name: String, of album: String) throws -> Data {
        try data(
            named: BoardScan.picture(
                named: name,
                of: album,
                in: titles.get()
            )
        )
    }

    static func data(named name: String) throws -> Data {
        if let kept = KeptPicture(id: name) {
            return try kept.data()
        }
        if let file = try bundledURL(named: name) {
            return try Data(contentsOf: file)
        }
        return gradient(named: name)
    }

    /// A person's kept picture as the boards draw it (`PictureTile`): the
    /// first is the person's picture, and each after it the board's variant
    /// 2 of it.
    static func keptPicture(of person: String, index: Int) -> BridgeImageRef {
        variantPicture(of: person, variant: index == 1 ? 1 : 2, place: index)
    }

    /// Another picture of a person, as `PictureTile`'s variant `variant`
    /// draws it: 1 is the person's picture, and 2, 6 and 9 filter it.
    static func variantPicture(
        of person: String,
        variant: Int,
        place: Int = 1
    ) -> BridgeImageRef {
        BridgeImageRef(
            id: KeptPicture(person: person, variant: variant, place: place).id,
            version: "1",
            imageType: .personPicture
        )
    }

    /// The id of a kept picture's image, which names its person, variant and
    /// place.
    private struct KeptPicture {
        let person: String
        let variant: Int
        let place: Int

        private static let mark = "/kept/"

        init(person: String, variant: Int, place: Int) {
            self.person = person
            self.variant = variant
            self.place = place
        }

        init?(id: String) {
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

        var id: String { "\(person)\(Self.mark)\(variant)/\(place)" }

        func data() throws -> Data {
            let picture = try BoardArtwork.data(named: person)
            switch variant {
            case 1: return picture
            // `grayscale(1) contrast(1.1)`
            case 2:
                return try Self.filtered(picture) { image in
                    let filter = CIFilter.colorControls()
                    filter.inputImage = image
                    filter.saturation = 0
                    filter.contrast = 1.1
                    return filter.outputImage
                }
            // `saturate(1.4)`
            case 6:
                return try Self.filtered(picture) { image in
                    Self.multiplied(image, by: Self.saturation(1.4))
                }
            // `hue-rotate(-20deg) saturate(1.2) brightness(1.05)`
            case 9:
                return try Self.filtered(picture) { image in
                    let rotated = Self.multiplied(
                        image,
                        by: Self.hueRotation(degrees: -20)
                    )
                    let saturated = rotated.flatMap {
                        Self.multiplied($0, by: Self.saturation(1.2))
                    }
                    return saturated.flatMap {
                        Self.multiplied(
                            $0,
                            by: [[1.05, 0, 0], [0, 1.05, 0], [0, 0, 1.05]]
                        )
                    }
                }
            default: throw CocoaError(.featureUnsupported)
            }
        }

        /// The colour matrix of CSS's `saturate(amount)`.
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

        /// The colour matrix of CSS's `hue-rotate(degrees)`.
        private static func hueRotation(degrees: CGFloat) -> [[CGFloat]] {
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

        /// `image` with its red, green and blue multiplied by `rows`, each
        /// clamped as CSS clamps a filter's result.
        private static func multiplied(
            _ image: CIImage,
            by rows: [[CGFloat]]
        ) -> CIImage? {
            let vectors = rows.map { CIVector(x: $0[0], y: $0[1], z: $0[2]) }
            let filter = CIFilter.colorMatrix()
            filter.inputImage = image
            filter.rVector = vectors[0]
            filter.gVector = vectors[1]
            filter.bVector = vectors[2]
            let clamp = CIFilter.colorClamp()
            clamp.inputImage = filter.outputImage
            return clamp.outputImage
        }

        /// `picture` through `filter`, as a CSS filter draws it.
        private static func filtered(
            _ picture: Data,
            by filter: (CIImage) -> CIImage?
        ) throws -> Data {
            // CSS filters work on sRGB values, where Core Image works in
            // linear light unless told otherwise.
            guard let input = CIImage(data: picture),
                let image = filter(input),
                let space = CGColorSpace(name: CGColorSpace.sRGB),
                let jpeg = CIContext(options: [.workingColorSpace: space])
                    .jpegRepresentation(
                        of: image,
                        colorSpace: space
                    )
            else { throw CocoaError(.fileReadCorruptFile) }
            return jpeg
        }
    }

    /// The folder scan's local image. A packaging failure fails the capture which asks for it.
    static func scannedFile(named name: String) throws -> BridgeFileVersion {
        try PreviewData.artVersion(at: fileURL(named: name))
    }

    static func fileURL(named name: String) throws -> URL {
        try bundledURL(named: name) ?? PreviewData.writeGradient(named: name)
    }

    static func gradient(named name: String) -> Data {
        let side: CGFloat = 600
        let hue = name.utf16.reduce(0) { ($0 * 31 + Int($1)) % 360 }
        guard
            let gradient = NSGradient(
                starting: hsl(hue, saturation: 0.42, lightness: 0.52),
                ending: hsl(hue + 48, saturation: 0.46, lightness: 0.24)
            )
        else {
            preconditionFailure("a cover gradient has two colours")
        }
        let image = NSImage(
            size: NSSize(width: side, height: side),
            flipped: false
        ) { rect in
            // From the top left corner to the bottom right one.
            gradient.draw(in: rect, angle: -45)
            return true
        }
        guard
            let tiff = image.tiffRepresentation,
            let bitmap = NSBitmapImageRep(data: tiff),
            let png = bitmap.representation(using: .png, properties: [:])
        else {
            preconditionFailure("placeholder art must encode as PNG")
        }
        return png
    }

    /// The colour CSS's `hsl(hue saturation lightness)` names, with the
    /// hue in degrees.
    private static func hsl(
        _ hue: Int,
        saturation: CGFloat,
        lightness: CGFloat
    ) -> NSColor {
        let brightness = lightness + saturation * min(lightness, 1 - lightness)
        return NSColor(
            hue: CGFloat(hue % 360) / 360,
            saturation: brightness == 0 ? 0 : 2 * (1 - lightness / brightness),
            brightness: brightness,
            alpha: 1
        )
    }
}
