import BaeKit
import Foundation
import UIKit

/// The artwork the boards draw by name: the design system's picture of that
/// name (the host's `Artwork` folder, whose `titles.json` lists them), or for
/// any other name a gradient from the name's hue, as the design system's
/// `Artwork` draws it.
enum BoardArtwork {
    /// The board's picture of `name`, as JPEG bytes (a gradient's are PNG).
    static func data(named name: String) throws -> Data {
        if try titles().contains(name) {
            return try Data(contentsOf: url(name, extension: "jpg"))
        }
        guard let png = gradient(named: name).pngData() else {
            preconditionFailure("a rendered gradient encodes as PNG")
        }
        return png
    }

    /// The image store of a scene, which answers each library image with the
    /// board's picture of its id, each gallery image with the picture of its
    /// cover or its file's id, and each person's avatar with the board's
    /// picture of the person: a scene names each cover and picture by the
    /// title the board draws (`ref`).
    static func store() -> ImageStore {
        ImageStore(
            fetchLibraryImageBytes: { image, _ in try data(named: image.id) },
            fetchReleaseImageBytes: { _, source, _ in
                switch source {
                case .cover(let image): try data(named: image.id)
                case .releaseFile(let fileId), .embeddedPicture(let fileId):
                    try scanData(named: fileId, of: "Low Tide Hours")
                }
            },
            fetchAvatarBytes: { person in
                try data(named: personPicture(named: person))
            }
        )
    }

    /// The picture of the set that the boards draw for a person, as the set has no pictures named for people.
    static func personPicture(named name: String) -> String {
        ["Ana": "Ines Hart", "Ben": "Oren Lusk", "Mara": "Mara Quill"][name] ?? name
    }

    /// The picture of the set that a scan or a catalog image named `name` of
    /// `album` draws, as the design system's gallery draws it: the album's own
    /// back, disc or booklet when the set has one, and its cover when it has
    /// none.
    static func scanData(named name: String, of album: String) throws -> Data {
        let words = name.lowercased()
        let kind =
            if words.contains("booklet") || words.contains("liner") {
                " booklet"
            }
            else if words.contains("disc") || words.contains("medium") {
                " disc"
            }
            else if ["back", "tray", "spine", "inlay"].contains(where: words.contains) {
                " back"
            }
            else {
                ""
            }
        return try data(named: titles().contains(album + kind) ? album + kind : album)
    }

    /// The library image the board draws for `name`.
    static func ref(
        _ name: String,
        type: BridgeLibraryImageType = .cover
    ) -> BridgeImageRef {
        BridgeImageRef(id: name, version: "1", imageType: type)
    }

    private static func titles() throws -> Set<String> {
        try JSONDecoder()
            .decode(
                Set<String>.self,
                from: Data(contentsOf: url("titles", extension: "json"))
            )
    }

    private static func url(_ name: String, extension ext: String) throws -> URL {
        guard
            let url = Bundle.main.url(
                forResource: name,
                withExtension: ext,
                subdirectory: "Artwork"
            )
        else {
            throw CocoaError(
                .fileNoSuchFile,
                userInfo: [NSFilePathErrorKey: "Artwork/\(name).\(ext)"]
            )
        }
        return url
    }

    private static func gradient(named name: String) -> UIImage {
        let side: CGFloat = 600
        let hue = name.utf16.reduce(0) { ($0 * 31 + Int($1)) % 360 }
        let colors = [
            hsl(hue, saturation: 0.42, lightness: 0.52).cgColor,
            hsl(hue + 48, saturation: 0.46, lightness: 0.24).cgColor,
        ]
        let format = UIGraphicsImageRendererFormat()
        format.scale = 1
        return UIGraphicsImageRenderer(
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
