import BaeKit
import Foundation

@testable import ShotsHarness

extension ShotScene {
    /// A cover the board's release has on Discogs: its place in the
    /// release's Discogs gallery and the side it shows.
    public struct BoardRemoteCover {
        let position: UInt32
        let type: BridgeCoverImageType

        /// Where the board's covers are served from.
        static let imageHost = "https://images.example/"

        /// The name of the cover's tile on the board, which the board draws
        /// the cover's art from: `Discogs · 1 · Front`.
        var tileName: String {
            "Discogs · \(position) · \(String(describing: type).capitalized)"
        }

        /// The key core gives the cover's picture.
        var key: BridgeCoverKey { .remote(url: imageUrl) }

        /// The address of the cover's image, which holds the tile's name so
        /// the shot's image store serves the art the board draws.
        var imageUrl: String {
            "\(Self.imageHost)\(tileName).jpg"
        }

        /// The art the board draws for the Discogs image at `url`.
        static func artName(forUrl url: String) -> String {
            // A title that holds a slash is the whole name, not its last part.
            if url.hasPrefix(Self.imageHost), url.hasSuffix(".jpg") {
                return String(url.dropFirst(Self.imageHost.count).dropLast(4))
            }
            let name = (url as NSString).lastPathComponent
            return (name as NSString).deletingPathExtension
        }
    }
}
