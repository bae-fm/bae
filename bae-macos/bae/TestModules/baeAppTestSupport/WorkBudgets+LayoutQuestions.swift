/// The size and alignment questions SwiftUI may ask all the views together
/// in each interaction, as many as it asks on the run's fixture.
extension WorkBudgets {
    static func layoutQuestions(in interaction: Interaction) -> Int? {
        switch interaction {
        case .openAlbumDetail: 2972
        case .changeAlbumDetail: 3446
        case .searchCatalog: 1995
        case .closeAlbumDetailByButton: 241
        case .closeAlbumDetailByCard: 84
        case .switchAlbumDetailInRow: 354
        case .switchAlbumDetailToAnotherRow: 522
        case .showArtists: 1606
        case .showComposers: 1539
        case .showAlbums: 1476
        case .reverseAlbumSort: 150
        case .addAlbumSortCriterion: 1444
        case .changeAlbumSortField: 1453
        case .removeAlbumSortCriterion: 310
        case .reverseArtistSort: 148
        case .changeArtistSortField: 1461
        case .reverseComposerSort: 120
        case .groupAlbumsByArtist: 255
        case .ungroupAlbums: 180
        case .scrollAlbumGrid: 39
        case .scrollGroupedAlbumGrid: 57
        case .openArtistFromGridHeading: 2112
        case .openArtistFromPinnedStrip: 1631
        case .pickAlbumCard: 94
        case .unpickAlbumCard: 94
        case .pickAlbumCardRange: 94
        case .playAlbumFromCardMenu: 340
        case .addAlbumToQueueFromCardMenu: 912
        case .addAlbumNextFromCardMenu: 900
        case .askToDeleteAlbumFromCardMenu: 2062
        case .deleteAlbum: 2096
        case .focusSearchFromViewMenu: 470
        case .focusSearchByClick: 446
        case .typeSearch: 3488
        case .typeSearchWithNoMatches: 1214
        case .openSearchAlbum: 2707
        case .openSearchAlbumFromImport: 4002
        case .openSearchTrack: 14173
        case .openSearchArtist: 0
        case .openSearchComposer: 2290
        case .openSearchWork: 2231
        }
    }
}
