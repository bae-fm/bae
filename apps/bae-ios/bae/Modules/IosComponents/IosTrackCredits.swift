import BaeKit
import BaeKitViews
import SwiftUI

/// A track's credits, the sheet that the Credits item of the track's menu
/// opens: the track's title in the bar with Done, its number under the bar
/// (`position`, as "Track 4"), then the sections (`sections`) core gives it,
/// each left out when it has nothing in it.
public struct IosTrackCredits: View {
    @CountsBody(IosTrackCredits.self)
    private var countsBody

    private let title: String
    private let position: String
    private let sections: [IosDetailsSection]

    public init(title: String, position: String, sections: [IosDetailsSection]) {
        self.title = title
        self.position = position
        self.sections = sections
    }

    public var body: some View {
        IosSheet(Text(verbatim: title), end: .done) {
            ScrollView {
                LazyVStack(alignment: .leading, spacing: 0) {
                    Text("Track \(position)")
                        .themeText(.detail)
                        .foregroundStyle(Theme.textSecondary)
                        .padding(.horizontal, ThemeSpace.edge)
                    IosDetailsSections(sections)
                }
                .padding(.bottom, ThemeSpace.section)
            }
        }
        .countsLayout(countsBody)
    }
}
