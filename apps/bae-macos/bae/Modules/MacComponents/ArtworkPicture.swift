import AppKit
import BaeKit
import BaeKitServices
import BaeKitViews
import Observation
import SwiftUI

/// A slot's picture over the plain missing-art tile, which shows until the
/// slot has a picture. It reads the slot's `ArtworkFace` in its own body, so
/// a picture's arrival runs this view alone and not the slot around it. It
/// takes no clicks: they reach the slot's shape and its retry tile.
struct ArtworkPicture: View {
    @CountsBody(ArtworkPicture.self)
    private var countsBody

    let face: ArtworkFace
    let content: ImageContent?
    /// The store's decoded picture of `content` at the slot's size, which
    /// the view draws until the slot's load answers.
    let cached: NSImage?
    let contentMode: ContentMode

    /// Drawn before a picture is available; nonzero so `aspectRatio` never
    /// sees 0/0.
    private static let emptyImage = NSImage(size: NSSize(width: 1, height: 1))

    var body: some View {
        let picture = face.picture(of: content) ?? cached
        Rectangle()
            .fill(Theme.missingArt)
            .opacity(picture == nil ? 1 : 0)
            .overlay {
                Image(nsImage: picture ?? Self.emptyImage)
                    .resizable()
                    .aspectRatio(contentMode: contentMode)
            }
            .allowsHitTesting(false)
            .countsLayout(countsBody)
    }
}

/// The picture a slot's last load answered, and the content it answered
/// for. A load hands its picture here, and only the slot's `ArtworkPicture`
/// reads it.
@MainActor
@Observable
final class ArtworkFace {
    private var answered: Answer?

    private struct Answer {
        let content: ImageContent
        /// Nil when the load found no bytes or failed.
        let picture: NSImage?
    }

    /// Takes a load's `picture` of `content`.
    func answer(_ picture: NSImage?, of content: ImageContent) {
        answered = Answer(content: content, picture: picture)
    }

    /// The picture the slot's load answered for `content`, nil when it has
    /// not answered for that content or found no picture.
    func picture(of content: ImageContent?) -> NSImage? {
        guard let answered, answered.content == content else { return nil }
        return answered.picture
    }
}
