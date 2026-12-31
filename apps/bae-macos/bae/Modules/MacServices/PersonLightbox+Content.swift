import BaeKit
import BaeKitServices

extension PersonLightbox {
    /// What the window's lightbox shows of the person's pictures.
    public var lightboxContent: LightboxContent<LightboxItem> {
        switch content {
        case .waiting:
            .waiting
        case .message(let message):
            .message(title: message.title, detail: message.detail)
        case .pictures(let pictures):
            .place(LightboxPlace(pictures))
        }
    }
}

extension LightboxPlace where Item == LightboxItem {
    fileprivate init(_ pictures: PersonLightboxPictures) {
        self.init(
            groups: pictures.groups.map { group in
                LightboxGroup(
                    title: group.title,
                    items: group.pictures.map(LightboxItem.init),
                    waiting: group.waiting
                )
            },
            current: LightboxItem(pictures.shown),
            neighbors: pictures.shown.neighbours.map {
                LightboxNeighbors(previous: $0.previous, next: $0.next)
            },
            showsStrip: pictures.showsStrip,
            discogsLine: pictures.discogsLine
        )
    }
}

extension LightboxItem {
    fileprivate init(_ picture: PersonLightboxPictures.Picture) {
        self.init(id: picture.id, label: picture.caption, image: picture.image)
    }
}
