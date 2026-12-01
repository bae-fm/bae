import AppKit
import BaeKit
import CryptoKit
import Foundation

@testable import bae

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

    /// The picture of the set that the boards draw for a person, as the set has no pictures named for people.
    static func personData(named name: String) throws -> Data {
        let pictures = [
            "Ana": "Ines Hart", "Ben": "Oren Lusk", "Mara": "Mara Quill",
        ]
        return try data(named: pictures[name] ?? name)
    }

    /// The picture of the set that a scan or a catalog image named `name` of
    /// `album` draws, as the design system's gallery draws it: the album's
    /// own back, disc or booklet when the set has one, and its cover when it
    /// has none.
    static func scanData(named name: String, of album: String) throws -> Data {
        let words = name.lowercased()
        let kind =
            if words.contains("booklet") || words.contains("liner") {
                " booklet"
            }
            else if words.contains("disc") || words.contains("medium") {
                " disc"
            }
            else if ["back", "tray", "spine", "inlay"]
                .contains(
                    where: words.contains
                )
            {
                " back"
            }
            else {
                ""
            }
        let scan =
            try titles.get().contains(album + kind) ? album + kind : album
        return try data(named: scan)
    }

    static func data(named name: String) throws -> Data {
        if let file = try bundledURL(named: name) {
            return try Data(contentsOf: file)
        }
        return gradient(named: name)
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
