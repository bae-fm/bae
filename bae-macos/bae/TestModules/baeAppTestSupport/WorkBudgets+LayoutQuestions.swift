/// The size and alignment questions SwiftUI may ask all the views together
/// in each interaction, as many as it asks on the run's fixture.
extension WorkBudgets {
    static func layoutQuestions(in interaction: Interaction) -> Int? {
        switch interaction {
        case .openAlbumDetail: 2972
        case .changeAlbumDetail: 3446
        case .searchCatalog: 2060
        case .closeAlbumDetailByButton: 90
        case .closeAlbumDetailByCard: 88
        case .switchAlbumDetailInRow: 354
        case .switchAlbumDetailToAnotherRow: 522
        case .showArtists: 1643
        case .showComposers: 1539
        case .showAlbums: 1476
        case .reverseAlbumSort: 150
        case .addAlbumSortCriterion: 1444
        case .changeAlbumSortField: 1453
        case .removeAlbumSortCriterion: 310
        case .reverseArtistSort: 148
        case .changeArtistSortField: 1496
        case .reverseComposerSort: 120
        case .groupAlbumsByArtist: 255
        case .ungroupAlbums: 180
        case .scrollAlbumGrid: 57
        case .scrollGroupedAlbumGrid: 57
        case .openArtistFromGridHeading: 2078
        case .openArtistFromPinnedStrip: 1639
        case .pickAlbumCard: 94
        case .unpickAlbumCard: 100
        case .pickAlbumCardRange: 100
        case .playAlbumFromCardMenu: 340
        case .addAlbumToQueueFromCardMenu: 24
        case .addAlbumNextFromCardMenu: 24
        case .askToDeleteAlbumFromCardMenu: 1988
        case .deleteAlbum: 2096
        case .focusSearchFromViewMenu: 148
        case .focusSearchByClick: 128
        case .typeSearch: 4444
        case .typeSearchWithNoMatches: 1102
        case .openSearchAlbum: 2469
        case .openSearchAlbumFromImport: 1716
        case .openSearchTrack: 2548
        case .openSearchArtist: 1821
        case .openSearchComposer: 1760
        case .openSearchWork: 1653
        }
    }
}
