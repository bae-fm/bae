import BaeKit

/// What one place of the album grid's rows shows.
enum AlbumGridCell: Identifiable, Equatable {
    /// An artist's heading, with the picture and album count of its group.
    case heading(BridgeLibraryBrowseSection)
    /// The album at `position` in the list.
    case album(position: Int, albumId: String, sectionId: String? = nil)
    /// A position whose row the list's window does not hold, in the group of
    /// the artist `sectionId` when the grid groups by artist.
    case placeholder(position: Int, sectionId: String? = nil)
    /// The open album's detail, under that album's row and drawn across the
    /// whole row.
    case detail(albumId: String)

    /// A slot's identity includes its artist section. Within that section, a
    /// column count that moves an album to another row moves the same view.
    /// A detail's identity is its key: the album it opened for. Opening
    /// another album of the same row keeps the key, and the slot shows the new
    /// album in place; an album of another row opens a detail of its own while
    /// the old one closes.
    enum Identity: Hashable {
        case heading(String)
        case album(String, sectionId: String? = nil)
        case placeholder(Int)
        case detail(String)

        var isDetail: Bool {
            if case .detail = self { return true }
            return false
        }
    }

    var id: Identity {
        switch self {
        case .heading(let section): .heading(section.id)
        case .album(_, let albumId, let sectionId):
            .album(albumId, sectionId: sectionId)
        case .placeholder(let position, _): .placeholder(position)
        case .detail(let albumId): .detail(albumId)
        }
    }

    var isDetail: Bool {
        if case .detail = self { return true }
        return false
    }

    /// A heading or the detail: drawn across its row.
    var spansRow: Bool {
        switch self {
        case .heading, .detail: true
        case .album, .placeholder: false
        }
    }
}

/// The card whose album's detail the grid shows: the album, at the list
/// position of the card the person opened.
struct AlbumGridOpenCard: Equatable {
    let albumId: String
    let position: Int
    /// What names the detail's slot: the album it opened for, which stays
    /// the slot's name while another album of the same row takes its place.
    let key: String

    init(albumId: String, position: Int, key: String? = nil) {
        self.albumId = albumId
        self.position = position
        self.key = key ?? albumId
    }
}
