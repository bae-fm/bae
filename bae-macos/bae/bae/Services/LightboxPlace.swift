import BaeKit
import Foundation

/// An image the lightbox shows; the strip and the stage each draw it at their
/// own size.
protocol LightboxImage: Identifiable, Equatable {
    var label: String { get }
    var image: ImageContent { get }
}

struct LightboxItem: LightboxImage {
    let id: String
    let label: String
    let image: ImageContent
}

/// The images before and after the one a lightbox shows, wrapping around the
/// ends.
struct LightboxNeighbors<ID: Hashable>: Equatable {
    let previous: ID
    let next: ID
}

/// The images of one source, which the strip lists under the source's name.
/// A source is `waiting` while the device has not stored its list: the strip
/// shows its name with a spinner after the images it has.
struct LightboxGroup<Item: LightboxImage>: Equatable, Identifiable {
    let title: String
    let items: [Item]
    var waiting = false

    var id: String { title }
}

/// Where a lightbox stands among its images: the sources its strip lists, the
/// one image it shows, and the ones before and after it, which a lone image
/// lacks. Whoever shows the lightbox works out the place and passes it in.
struct LightboxPlace<Item: LightboxImage>: Equatable {
    let groups: [LightboxGroup<Item>]
    let current: Item
    let neighbors: LightboxNeighbors<Item.ID>?

    /// A place whose images are all of one source, which the strip names
    /// *Images*.
    init(items: [Item], current: Item, neighbors: LightboxNeighbors<Item.ID>?) {
        self.init(
            groups: [
                LightboxGroup(title: String(localized: "Images"), items: items)
            ],
            current: current,
            neighbors: neighbors,
            showsStrip: neighbors != nil
        )
    }

    init(
        groups: [LightboxGroup<Item>],
        current: Item,
        neighbors: LightboxNeighbors<Item.ID>?,
        showsStrip: Bool
    ) {
        self.groups = groups
        self.current = current
        self.neighbors = neighbors
        self.showsStrip = showsStrip
    }

    /// Whether the lightbox moves between images.
    var canCycle: Bool { neighbors != nil }

    /// Whether the lightbox shows its strip.
    let showsStrip: Bool
}
