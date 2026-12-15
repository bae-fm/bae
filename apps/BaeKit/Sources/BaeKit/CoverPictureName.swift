import Foundation

public enum CoverPictureName {
    /// What a catalog's picture shows, for a place whose group names the catalog:
    /// the types the archive gives it ("Front", "Back and Booklet"), the catalog's
    /// comment when it gives none, and "Other" when it gives neither. A lead image
    /// is the front, and the album's own is the front "(album)".
    public static func text(for label: BridgeCoverLabel) -> String {
        let word = { (type: BridgeCoverImageType) in
            localizedCoreString(bridgeCoverImageTypeKey(imageType: type))
        }
        switch label {
        case .lead(let releaseGroup, let pictureType):
            let shows = word(pictureType)
            guard releaseGroup else { return shows }
            return localizedCoreString("core.cover.label.release_group", shows)
        case .gallery(let types, let comment):
            if !types.isEmpty {
                return ListFormatter.localizedString(byJoining: types.map(word))
            }
            return comment.isEmpty ? word(.other) : comment
        }
    }
}
