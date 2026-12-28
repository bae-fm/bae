#if DEBUG
    import BaeKit
    import BaeKitStore

    /// What core answers the reads of one person's page, the editor and the
    /// pictures sheet for one person: the head, the sections with their rows,
    /// the bio and links, and the editor's text and pictures.
    public struct FakePerson: Sendable {
        public var head: BridgePersonHead
        public var sections: [BridgePersonSection]
        public var shownText: BridgePersonShownText
        /// The tiles of each albums or role section.
        public var albums: [BridgePersonSectionKind: [BridgeAlbumAppearance]]
        /// The rows of the Members and Member of sections.
        public var members: [BridgePersonSectionKind: [BridgePersonMember]]
        /// The rows of the Works section.
        public var works: [BridgePersonWork]
        /// The listing of the page, where the catalogs list more than the
        /// library holds; nil for the library's sections with each list saved
        /// whole.
        public var listing: BridgePersonListing?
        /// The rows of each section's list where the catalogs add to them;
        /// a section with none here lists `albums` or `works`.
        public var listed: [BridgePersonSectionKind: [BridgeListedItem]]
        public var editText: BridgePersonEditText
        public var pictures: BridgePersonPictures
        public var sourcePictures: BridgePersonSourcePictures

        public var personId: String { head.personId }

        public init(
            head: BridgePersonHead,
            sections: [BridgePersonSection] = [],
            shownText: BridgePersonShownText = BridgePersonShownText(
                bio: nil,
                links: nil,
                discogsPage: nil
            ),
            albums: [BridgePersonSectionKind: [BridgeAlbumAppearance]] = [:],
            members: [BridgePersonSectionKind: [BridgePersonMember]] = [:],
            works: [BridgePersonWork] = [],
            listing: BridgePersonListing? = nil,
            listed: [BridgePersonSectionKind: [BridgeListedItem]] = [:],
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
                )
        ) {
            self.head = head
            self.sections = sections
            self.shownText = shownText
            self.albums = albums
            self.members = members
            self.works = works
            self.listing = listing
            self.listed = listed
            self.editText = editText
            self.pictures = pictures
            self.sourcePictures = sourcePictures
        }
    }
#endif
