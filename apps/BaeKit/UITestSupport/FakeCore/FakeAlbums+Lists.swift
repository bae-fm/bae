#if DEBUG
    import BaeKit
    import BaeKitServices

    extension FakeAlbums {
        private func requiredPeople(for list: BridgeAlbumsList)
            throws -> FakePeopleState
        {
            guard let people else {
                throw line.fail("The test gave no people for \(list)")
            }
            return people
        }

        func count(for list: BridgeAlbumsList) throws -> BridgeAlbumsListCount {
            switch (list, try rows(for: list)) {
            case (.albumGrid(_, let grouped), .albums(let rows)):
                return BridgeAlbumsListCount(
                    rows: UInt64(rows.count),
                    items: UInt64(Set(rows.map { $0.album.id }).count),
                    extra: .albumGrid(
                        canShuffle: !rows.isEmpty,
                        grouped: grouped,
                        everyCardShowsArtistLine: !grouped
                    )
                )
            case (.artists, .artists(let rows)):
                return BridgeAlbumsListCount(
                    rows: UInt64(rows.count),
                    items: UInt64(rows.count),
                    extra: .none
                )
            case (.composers, .composers(let rows)):
                return BridgeAlbumsListCount(
                    rows: UInt64(rows.count),
                    items: UInt64(rows.count),
                    extra: .none
                )
            default:
                throw line.fail(
                    "The test supplied the wrong row type for \(list)"
                )
            }
        }

        func place(for request: PlaceRequest) throws -> BridgeAlbumPlace? {
            let rows = try gridRows(
                for: .albumGrid(
                    sort: request.sort,
                    groupByArtist: request.groupByArtist
                )
            )
            let sections = request.groupByArtist ? try groupedSections : nil
            func sectionId(at position: UInt64) throws -> String? {
                guard let sections else { return nil }
                guard
                    let section = BridgeLibraryBrowseSection.containing(
                        position,
                        in: sections
                    )
                else {
                    throw line.fail(
                        "The grouped album fixture has no section at position \(position)."
                    )
                }
                return section.id
            }
            let position = BridgeLibraryBrowseSection.card(
                among: rows.indices.filter {
                    rows[$0].album.id == request.albumId
                },
                in: request.sectionId,
                of: sections ?? []
            )
            return try position.map {
                BridgeAlbumPlace(
                    position: UInt64($0),
                    sectionId: try sectionId(at: UInt64($0))
                )
            }
        }

        var groupedSections: [BridgeLibraryBrowseSection] {
            get throws {
                let given =
                    if let written { written.sections }
                    else { sections }
                guard let given else {
                    throw line.fail(
                        "The test supplied no grouped album sections."
                    )
                }
                return given
            }
        }

        func rows(for list: BridgeAlbumsList) throws -> BridgeAlbumsListRows {
            switch list {
            case .albumGrid:
                return .albums(rows: try gridRows(for: list))
            case .artists:
                if let browseRows { return browseRows(list) }
                return .artists(rows: try requiredPeople(for: list).artists)
            case .composers:
                if let browseRows { return browseRows(list) }
                return .composers(rows: try requiredPeople(for: list).composers)
            }
        }

        private func gridRows(for list: BridgeAlbumsList) throws
            -> [BridgeAlbumAppearance]
        {
            let fixture: [BridgeAlbumAppearance]
            if let written {
                fixture = written.rows
            }
            else if let browseRows {
                guard case .albums(let rows) = browseRows(list) else {
                    throw line.fail(
                        "The test supplied the wrong row type for \(list)"
                    )
                }
                fixture = rows
            }
            else {
                fixture = rows
            }
            let deleted = deletedAlbums
            return fixture.filter { !deleted.contains($0.album.id) }
        }
    }
#endif
