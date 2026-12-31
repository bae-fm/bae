#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    /// What core answers the reads of one person's page, the editor and the
    /// pictures sheet for one person: the head, the sections with their rows,
    /// the bio and links, and the editor's text and pictures.
    public struct FakePerson: Sendable {
        public var head: BridgePersonHead
        public var sections: [BridgeListedSection]
        public var shownText: BridgePersonShownText
        /// The albums the library holds of each Albums or role section.
        public var albums: [BridgePersonSectionKind: [BridgeAlbumAppearance]]
        /// The rows of the Members and Member of sections.
        public var members: [BridgeMembershipSection: [BridgePersonMember]]
        /// The rows of the *Works* list that the library holds.
        public var works: [BridgePersonWork]
        /// The listing of the page, where the catalogs list more than the
        /// library holds; nil for the library's sections with each list saved
        /// whole.
        public var listing: BridgePersonListing?
        /// The albums of each section's list where the catalogs add to them;
        /// a section with none here lists `albums`.
        public var listedAlbums: [BridgePersonSectionKind: [BridgeListedAlbum]]
        /// The rows of the *Works* list where the catalogs add to them; nil
        /// for `works` alone.
        public var listedWorks: [BridgeListedWork]?
        /// Where the Discogs data notice under a whole list of albums with
        /// what the catalogs list leads.
        public var wholeListDiscogsPage: URL?
        public var editText: BridgePersonEditText
        public var pictures: BridgePersonPictures
        public var sourcePictures: BridgePersonSourcePictures
        /// What the lightbox over the person's page shows.
        public var gallery: BridgePersonGallery

        public var personId: String { head.personId }

        public init(
            head: BridgePersonHead,
            sections: [BridgeListedSection] = [],
            shownText: BridgePersonShownText = BridgePersonShownText(
                bio: nil,
                links: nil,
                discogsPage: nil
            ),
            albums: [BridgePersonSectionKind: [BridgeAlbumAppearance]] = [:],
            members: [BridgeMembershipSection: [BridgePersonMember]] = [:],
            works: [BridgePersonWork] = [],
            listing: BridgePersonListing? = nil,
            listedAlbums: [BridgePersonSectionKind: [BridgeListedAlbum]] = [:],
            listedWorks: [BridgeListedWork]? = nil,
            wholeListDiscogsPage: URL? = nil,
            editText: BridgePersonEditText = BridgePersonEditText(
                nameSource: nil,
                linksSource: nil,
                language: "en",
                bio: nil,
                links: [],
                languages: nil,
                discogsPage: nil
            ),
            pictures: BridgePersonPictures = BridgePersonPictures(
                pictures: [],
                count: 0
            ),
            sourcePictures: BridgePersonSourcePictures =
                BridgePersonSourcePictures(
                    sections: [],
                    asking: nil,
                    unreachable: nil
                ),
            gallery: BridgePersonGallery = .noPictures
        ) {
            self.head = head
            self.sections = sections
            self.shownText = shownText
            self.albums = albums
            self.members = members
            self.works = works
            self.listing = listing
            self.listedAlbums = listedAlbums
            self.listedWorks = listedWorks
            self.wholeListDiscogsPage = wholeListDiscogsPage
            self.editText = editText
            self.pictures = pictures
            self.sourcePictures = sourcePictures
            self.gallery = gallery
        }
    }
#endif
