import BaeKit
import BaeKitViews
import MacServices
import SwiftUI

/// One pane of the settings window: its bold title at the top left, the
/// pane's content under it.
struct SettingsPane<Content: View>: View {
    @CountsBody(SettingsPane.self)
    private var countsBody

    let page: SettingsPage
    @ViewBuilder
    let content: Content

    init(_ page: SettingsPage, @ViewBuilder content: () -> Content) {
        self.page = page
        self.content = content()
    }

    var body: some View {
        VStack(alignment: .leading, spacing: 0) {
            MacPageHeading(title: Text(page.title))
                .placedInPane()
            content
                .environment(\.settingsPage, page)
                .frame(
                    maxWidth: .infinity,
                    maxHeight: .infinity,
                    alignment: .top
                )
        }
        .countsLayout(countsBody)
    }
}

extension EnvironmentValues {
    /// The page of the Settings pane a view is on, a sheet over the pane
    /// included when the pane's content presents it; nil outside a pane.
    @Entry
    var settingsPage: SettingsPage?
}

/// The measures of a pane's edges: the boards' 18 pt over the title and 20 pt
/// at the sides.
enum SettingsPaneMetrics {
    static let sideInset: CGFloat = 20
    static let topInset: CGFloat = 18
}
