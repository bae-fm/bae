#if DEBUG
    import BaeKit
    import BaeKitStore

    /// What a write that changes the album list leaves of it, and the reads
    /// that owe an answer after one.
    final class FakeAlbumListChange: Sendable {
        let deleted = Recorded<Set<String>>([])
        /// The grid's rows and artist sections once `changeList` gave them.
        let rows = Recorded<[BridgeAlbumAppearance]?>(nil)
        let sections = Recorded<[BridgeLibraryBrowseSection]?>(nil)
        let sectionReads = CallLog<FakeAlbumSectionsRead>()
        let listReads = CallLog<
            (list: BridgeAlbumsList, read: FakeAlbumsListView)
        >()
        let countReads = CallLog<
            (list: BridgeAlbumsList, read: FakeAlbumsListCount)
        >()
        let placeReads = CallLog<
            (request: FakeAlbums.PlaceRequest, read: FakeAlbumPlaceRead)
        >()
    }

    extension FakeAlbums {
        var deletedAlbums: Set<String> { listChange?.deleted.value ?? [] }
        var changedRows: [BridgeAlbumAppearance]? { listChange?.rows.value }
        var changedSections: [BridgeLibraryBrowseSection]? {
            listChange?.sections.value
        }

        public func removeFromList(_ albumId: String) {
            guard let listChange else {
                preconditionFailure("The test supplied no list change.")
            }
            listChange.deleted.change { $0.insert(albumId) }
            oweListReads(listChange)
        }

        /// A write left the grid with `rows` and, grouped by artist,
        /// `sections`: every list, count, sections and place read owes its
        /// new answer.
        public func changeList(
            rows: [BridgeAlbumAppearance],
            sections: [BridgeLibraryBrowseSection]? = nil
        ) {
            guard let listChange else {
                preconditionFailure("The test supplied no list change.")
            }
            listChange.rows.change { $0 = rows }
            listChange.sections.change { $0 = sections }
            oweListReads(listChange)
            if let sections {
                for read in listChange.sectionReads.all {
                    read.owe(sections)
                }
            }
        }

        private func oweListReads(_ listChange: FakeAlbumListChange) {
            for (list, read) in listChange.listReads.all {
                read.owe(Result { try rows(for: list) })
            }
            for (list, read) in listChange.countReads.all {
                read.owe(Result { try count(for: list) })
            }
            for (request, read) in listChange.placeReads.all {
                read.changed(to: Result { try place(for: request) })
            }
        }
    }
#endif
