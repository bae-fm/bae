import BaeKit
import BaeKitStore

#if DEBUG
    extension AlbumListQueries {
        /// The reads of an album list that marks no row, over `queries`, for
        /// shots and tests of a screen that opens no detail.
        public static func unmarked(
            _ queries: BridgeListQueries<BridgeAlbumAppearance>
        ) -> AlbumListQueries {
            AlbumListQueries { _ in queries }
        }

        /// An album list over fixed, already-sorted rows, for shots and tests:
        /// as `BridgeListQueries.fixed`, with a view that also marks the
        /// marked cards' rows as core's album window does. Each set of cards
        /// counts in `answers` until the list answers it.
        public static func fixed(
            _ rows: [BridgeAlbumAppearance],
            answers: UnansweredCount,
            sections: [BridgeLibraryBrowseSection] = [],
            extra: LibraryListCount.Extra
        ) -> AlbumListQueries {
            let reads = BridgeListQueries<BridgeAlbumAppearance>
                .fixed(
                    rows,
                    answers: answers,
                    sections: sections,
                    extra: extra
                )
            return AlbumListQueries { marks in
                BridgeListQueries(
                    view: fixedView(
                        of: rows,
                        answers: answers,
                        sections: sections,
                        marks: marks
                    ),
                    count: reads.count,
                    sections: reads.sections
                )
            }
        }

        /// What a fixed album list's view was last asked for.
        private struct FixedViewRequest: Sendable {
            var shown: ClosedRange<Int>
            /// The cards to mark, nil until the view is given some.
            var cards: [BridgeAlbumCard]?
        }

        private static func fixedView(
            of rows: [BridgeAlbumAppearance],
            answers: UnansweredCount,
            sections: [BridgeLibraryBrowseSection],
            marks: AlbumCardMarks
        ) -> @Sendable (UInt64, UInt64) -> ListViewQuery<BridgeAlbumAppearance>
        {
            { first, last in
                let requests = FixedRequests<FixedViewRequest>(
                    answers: answers
                )
                let asked = Recorded(
                    FixedViewRequest(shown: Int(first)...Int(last))
                )
                requests.request(asked.value)
                /// Changes the last request and asks for its rows.
                @Sendable
                func ask(_ change: (inout FixedViewRequest) -> Void) {
                    requests.request(
                        asked.change {
                            change(&$0)
                            return $0
                        }
                    )
                }
                return ListViewQuery(
                    setVisible: { first, last in
                        ask { $0.shown = Int(first)...Int(last) }
                    },
                    values: PulledValues(
                        read: {
                            let request = try await requests.take()
                            let window =
                                BridgeListQueries<BridgeAlbumAppearance>
                                .fixedDelivery(
                                    first: request.shown.lowerBound,
                                    last: request.shown.upperBound,
                                    rows: rows
                                )
                            let markedRows = request.cards.map {
                                markedRows(
                                    for: $0,
                                    of: rows,
                                    in: window,
                                    sections: sections
                                )
                            }
                            return ListViewAnswer(
                                window: ListViewDelivery(
                                    start: window.start,
                                    rows: window.rows,
                                    groups: windowGroups(
                                        of: window,
                                        sections: sections
                                    )
                                ),
                                taken: { marks.take(markedRows) }
                            )
                        },
                        cancel: { requests.close() }
                    ),
                    opened: {
                        marks.opened { cards in ask { $0.cards = cards } }
                    }
                )
            }
        }

        /// The artists' groups the rows of `window` are in, as core's album
        /// window names them: each of `sections` that has one of those rows.
        public static func windowGroups(
            of window: ListViewDelivery<BridgeAlbumAppearance>,
            sections: [BridgeLibraryBrowseSection]
        ) -> [BridgeAlbumGridWindowGroup] {
            let positions = window.start..<(window.start + window.rows.count)
            return
                sections.filter { section in
                    let first = Int(section.firstPosition)
                    return positions.overlaps(
                        first..<(first + Int(section.albumCount))
                    )
                }
                .map {
                    BridgeAlbumGridWindowGroup(
                        sectionId: $0.id,
                        firstPosition: $0.firstPosition
                    )
                }
        }

        /// Which of the rows of `window` each of `cards` is, as core's album
        /// window marks them, over all of the list's `rows`: the album's card
        /// in the card's section when `sections` groups the rows and that
        /// section has the album, else the album's first card.
        public static func markedRows(
            for cards: [BridgeAlbumCard],
            of rows: [BridgeAlbumAppearance],
            in window: ListViewDelivery<BridgeAlbumAppearance>,
            sections: [BridgeLibraryBrowseSection]
        ) -> [BridgeAlbumMarkedRow] {
            cards.map { card in
                let positions = rows.indices.filter {
                    rows[$0].album.id == card.albumId
                }
                let marked =
                    BridgeLibraryBrowseSection.card(
                        among: positions,
                        in: card.sectionId,
                        of: sections
                    )
                    .flatMap {
                        window.rows.indices.contains($0 - window.start)
                            ? $0 : nil
                    }
                return BridgeAlbumMarkedRow(
                    card: card,
                    row: marked.map { position in
                        BridgeAlbumWindowRow(
                            index: UInt64(position - window.start),
                            sectionId: BridgeLibraryBrowseSection.containing(
                                UInt64(position),
                                in: sections
                            )?
                            .id
                        )
                    }
                )
            }
        }
    }

    extension AlbumList {
        /// A pre-populated list for shots and tests, seeded with
        /// `albums` so the view renders without waiting for an async
        /// round-trip.
        ///
        /// Rows render in the order given. The live grid is ordered by the database,
        /// through the `ORDER BY` its window queries build; a shot holds a hand-written
        /// list with no database, so it presents the order its author wrote.
        public static func preview(albums: [BridgeAlbum]) -> AlbumList {
            let rows = albums.map {
                BridgeAlbumAppearance(
                    album: $0,
                    primaryReleaseUnplayable: false,
                    displayArtistLine: $0.artistLine
                )
            }
            let extra = LibraryListCount.Extra.albums(
                .albumGrid(
                    canShuffle: true,
                    grouped: false,
                    everyCardShowsArtistLine: true
                )
            )
            let list = AlbumList(
                queries: .fixed(rows, answers: UnansweredCount(), extra: extra),
                onError: { _ in },
            )
            list.preloadRows(rows: rows, extra: extra)
            return list
        }
    }
#endif
