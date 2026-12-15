/// The size, placement and alignment questions SwiftUI may ask all the views
/// together in each interaction, as many as it asks on the run's fixture.
extension WorkBudgets {
    static func layoutQuestions(in interaction: Interaction) -> Int {
        switch interaction {
        case .openAlbumDetail: 1004
        }
    }
}
