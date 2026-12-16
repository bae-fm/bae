#if DEBUG
    import BaeKit

    extension FakeAlbums {
        private func requiredPeople(for list: BridgeAlbumsList)
            -> FakePeopleState
        {
            guard let people else {
                preconditionFailure("the test gave no people for \(list)")
            }
            return people
        }

        func count(for list: BridgeAlbumsList) -> BridgeAlbumsListCount {
            switch rows(for: list) {
            case .albums(let rows):
                guard case .albumGrid(_, let grouped) = list else {
                    preconditionFailure(
                        "a fake count got album rows for \(list)"
                    )
                }
                return BridgeAlbumsListCount(
                    rows: UInt64(rows.count),
                    items: UInt64(Set(rows.map { $0.album.id }).count),
                    extra: .albumGrid(
                        canShuffle: !rows.isEmpty,
                        grouped: grouped,
                        everyCardShowsArtistLine: !grouped
                    )
                )
            case .artists(let rows):
                return BridgeAlbumsListCount(
                    rows: UInt64(rows.count),
                    items: UInt64(rows.count),
                    extra: .none
                )
            case .composers(let rows):
                return BridgeAlbumsListCount(
                    rows: UInt64(rows.count),
                    items: UInt64(rows.count),
                    extra: .none
                )
            case .albumTracks:
                preconditionFailure(
                    "album tracks do not use the library's list view"
                )
            }
        }

        func rows(for list: BridgeAlbumsList) -> BridgeAlbumsListRows {
            let answer: BridgeAlbumsListRows
            if let browseRows {
                answer = browseRows(list)
            }
            else {
                switch list {
                case .albumGrid:
                    answer = .albums(rows: rows)
                case .artists:
                    answer = .artists(rows: requiredPeople(for: list).artists)
                case .composers:
                    answer = .composers(
                        rows: requiredPeople(for: list).composers
                    )
                }
            }

            guard case .albums(let rows) = answer else { return answer }
            let deleted = deleted.value
            return .albums(rows: rows.filter { !deleted.contains($0.album.id) })
        }
    }
#endif
