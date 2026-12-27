import Foundation

/// The line for Discogs' data notice under the caption of a lightbox whose
/// images include a Discogs picture, which the lightbox keeps for each of them,
/// so that the image keeps its size and place as the person moves between them.
public struct LightboxDiscogsLine: Equatable, Sendable {
    /// The page the notice opens while the shown image is from Discogs; nil
    /// while it is not, where the line is empty.
    public let page: URL?

    public init(page: URL?) {
        self.page = page
    }

    /// The line of a lightbox whose sources open `sourcePages` with their
    /// notices, while it shows an image that opens `page`; none where no
    /// source is from Discogs.
    public static func of(
        sourcePages: [URL?],
        page: URL?
    ) -> LightboxDiscogsLine? {
        sourcePages.contains { $0 != nil }
            ? LightboxDiscogsLine(page: page) : nil
    }
}
