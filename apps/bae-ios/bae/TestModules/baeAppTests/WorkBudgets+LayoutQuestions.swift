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
        case .openTransferActivity: 410
        case .closeTransferActivity: 186
        case .openPinningFromActivity: 769
        case .pausePinningFromActivity: 100
        case .resumePinningFromActivity: 107
        case .openSyncFromActivity: 854
        case .showActivityProblem: 244
        case .dismissActivityProblem: 79
        case .pausePinQueue: 87
        case .resumePinQueue: 81
        case .retryPinQueue, .retryPin: 128
        case .showPinFailure: 31
        case .cancelPin: 86
        case .choosePinsAtOnce: 29
        case .leavePinning: 375
        case .openStorageReleases: 528
        case .filterStoragePinned, .filterStorageAll: 46
        case .filterStorageNotPinned: 49
        case .leaveStorageReleases: 188
        case .pinAlbumRelease: 174
        case .askToUnpinAlbumRelease: 246
        case .unpinAlbumRelease: 82
        }
    }
}
