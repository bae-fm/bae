#if DEBUG
    import BaeKit
    import BaeKitStore

    /// What a write that changes the album list leaves of it, and the reads
    /// that owe an answer after one.
    final class FakeAlbumListChange: Sendable {
        /// The grid's rows after a write, and its artist sections, which a
        /// write to a grid that stays flat gives none of.
        struct Written: Sendable {
            let rows: [BridgeAlbumAppearance]
            let sections: [BridgeLibraryBrowseSection]?
        }

        let deleted = Recorded<Set<String>>([])
        /// What `changeList` said a write left, nil before it.
        let written = Recorded<Written?>(nil)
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
        var written: FakeAlbumListChange.Written? { listChange?.written.value }

        public func removeFromList(_ albumId: String) {
            guard let listChange else {
                preconditionFailure("The test supplied no list change.")
            }
            listChange.deleted.change { $0.insert(albumId) }
            rerunListReads()
        }

        /// A write left the grid with `rows` and, grouped by artist,
        /// `sections`: every list, count, sections and place read owes its
        /// new answer. A grouped grid's reads fail without `sections`.
        public func changeList(
            rows: [BridgeAlbumAppearance],
            sections: [BridgeLibraryBrowseSection]? = nil
        ) {
            guard let listChange else {
                preconditionFailure("The test supplied no list change.")
            }
            listChange.written.change {
                $0 = FakeAlbumListChange.Written(
                    rows: rows,
                    sections: sections
                )
            }
            rerunListReads()
            for read in listChange.sectionReads.all {
                read.owe(Result { try groupedSections })
            }
        }

        /// The next answer of each open list's count is the failure `error`.
        public func failListCounts(_ error: BridgeError) {
            guard let listChange else {
                preconditionFailure("The test supplied no list change.")
            }
            for (_, read) in listChange.countReads.all {
                read.owe(.failure(error))
            }
        }

        /// Each open read of where a card of `albumId` is owes the failure
        /// `error`.
        public func failPlaces(of albumId: String, _ error: BridgeError) {
            guard let listChange else {
                preconditionFailure("The test supplied no list change.")
            }
            for (request, read) in listChange.placeReads.all
            where request.albumId == albumId {
                read.changed(to: .failure(error))
            }
        }

        /// Every open list, count and place read runs again and owes its
        /// answer, as a live query does after a write: a read that failed
        /// answers.
        public func rerunListReads() {
            guard let listChange else {
                preconditionFailure("The test supplied no list change.")
            }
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
