import BaeKit
import BaeKitServices
import Foundation

/// An image the lightbox shows; the strip and the stage each draw it at their
/// own size.
public protocol LightboxImage: Identifiable, Equatable {
    var label: String { get }
    var image: ImageContent { get }
}

public struct LightboxItem: LightboxImage {
    public let id: String
    public let label: String
    public let image: ImageContent
}

/// The images before and after the one a lightbox shows, wrapping around the
/// ends.
public struct LightboxNeighbors<ID: Hashable>: Equatable {
    public let previous: ID
    public let next: ID
}

/// The images of one source, which the strip lists under the source's name.
/// A source is `waiting` while the device has not stored its list: the strip
/// shows its name with a spinner after the images it has.
public struct LightboxGroup<Item: LightboxImage>: Equatable, Identifiable {
    public let title: String
    public let items: [Item]
    public var waiting = false

    public var id: String { title }
}

/// Where a lightbox stands among its images: the sources its strip lists, the
/// one image it shows, and the ones before and after it, which a lone image
/// lacks. Whoever shows the lightbox works out the place and passes it in.
public struct LightboxPlace<Item: LightboxImage>: Equatable {
    public let groups: [LightboxGroup<Item>]
    public let current: Item
    public let neighbors: LightboxNeighbors<Item.ID>?

    /// A place whose images are all of one source, which the strip names
    /// *Images*.
    init(items: [Item], current: Item, neighbors: LightboxNeighbors<Item.ID>?) {
        self.init(
            groups: [
                LightboxGroup(title: String(localized: "Images"), items: items)
            ],
            current: current,
            neighbors: neighbors,
            showsStrip: neighbors != nil,
            discogsLine: nil
        )
    }

    init(
        groups: [LightboxGroup<Item>],
        current: Item,
        neighbors: LightboxNeighbors<Item.ID>?,
        showsStrip: Bool,
        discogsLine: LightboxDiscogsLine?
    ) {
        self.groups = groups
        self.current = current
        self.neighbors = neighbors
        self.showsStrip = showsStrip
        self.discogsLine = discogsLine
    }

    /// Whether the lightbox moves between images.
    public var canCycle: Bool { neighbors != nil }

    /// Whether the lightbox shows its strip.
    public let showsStrip: Bool

    /// The notice's line; nil when no image is from Discogs.
    public let discogsLine: LightboxDiscogsLine?
}

/// What a lightbox shows: a picture with its place among the others, or, for a
/// person with no picture to show, the wait for one or the words in its place.
public enum LightboxContent<Item: LightboxImage>: Equatable {
    case place(LightboxPlace<Item>)
    /// No picture yet, while a source is asked.
    case waiting
    /// No picture to show, and why.
    case message(title: String, detail: String?)

    /// Where the lightbox stands among its pictures, while it shows one.
    public var place: LightboxPlace<Item>? {
        if case .place(let place) = self {
            place
        }
        else {
            nil
        }
    }
}
