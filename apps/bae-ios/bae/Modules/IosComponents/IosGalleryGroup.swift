import BaeKit
import BaeKitServices

/// One picture of a lightbox, worded and ready for the pager and the strip to
/// draw, which `Key` tells from the lightbox's others.
public struct GalleryPicture<Key: Hashable & Sendable>: Identifiable, Equatable {
    public let key: Key
    /// The picture's name, as the caption and VoiceOver say it.
    public let name: String
    public let content: ImageContent

    public var id: Key { key }

    public init(key: Key, name: String, content: ImageContent) {
        self.key = key
        self.name = name
        self.content = content
    }
}

/// One group core gives, worded: the pictures it lists under its name. A
/// group `waiting` for its source's answer has none yet.
public struct IosGalleryGroup<Key: Hashable & Sendable>: Identifiable, Equatable {
    public let id: String
    let name: String
    public let pictures: [GalleryPicture<Key>]
    let waiting: Bool

    public init(
        id: String,
        name: String,
        pictures: [GalleryPicture<Key>],
        waiting: Bool = false
    ) {
        self.id = id
        self.name = name
        self.pictures = pictures
        self.waiting = waiting
    }
}
