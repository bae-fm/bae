import BaeKit
import BaeKitViews
import MacServices
import SwiftUI

/// One pane of the settings window: its bold title at the top left, the
/// pane's content under it.
struct SettingsPane<Content: View>: View {
    @CountsBody(SettingsPane.self)
    private var countsBody

    let tab: SettingsTab
    @ViewBuilder
    let content: Content

    init(_ tab: SettingsTab, @ViewBuilder content: () -> Content) {
        self.tab = tab
        self.content = content()
    }

    var body: some View {
        VStack(alignment: .leading, spacing: 0) {
            MacPageHeading(title: Text(tab.title))
                .placedInPane()
            content
                .frame(
                    maxWidth: .infinity,
                    maxHeight: .infinity,
                    alignment: .top
                )
        }
        .countsLayout(countsBody)
    }
}

/// The measures of a pane's edges: the boards' 18 pt over the title and 20 pt
/// at the sides.
enum SettingsPaneMetrics {
    static let sideInset: CGFloat = 20
    static let topInset: CGFloat = 18
}
