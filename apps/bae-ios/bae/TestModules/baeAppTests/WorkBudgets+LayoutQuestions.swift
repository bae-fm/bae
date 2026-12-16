/// The size, placement and alignment questions SwiftUI may ask all the views
/// together in each interaction, as many as it asks on the run's fixture.
extension WorkBudgets {
    static func layoutQuestions(in interaction: Interaction) -> Int {
        switch interaction {
        case .openAlbumDetail: 1004
        case .openHistory: 427
        case .openEmptyHistory: 251
        case .showAPersonsPlays: 132
        case .showAPersonWithNoPlays: 106
        case .openPlayedAlbum: 740
        case .openLibraries: 332
        case .leaveLibraries: 366
        case .openLibraryDetails: 449
        case .askToRemoveLibrary: 356
        case .removeLibrary: 480
        case .switchLibrary: 430
        case .removeOpenLibrary: 1804
        }
    }
}
