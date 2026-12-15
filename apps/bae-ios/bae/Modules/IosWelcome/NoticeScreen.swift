import BaeKit
import BaeKitViews
import IosComponents
import SwiftUI

/// A notice that fills the screen, centred, as a failed open or a recovery
/// shows it, with Details over its error when it has one.
struct NoticeScreen: View {
    @CountsBody(NoticeScreen.self)
    private var countsBody

    let notice: IosNotice
    @Binding
    var details: DisplayError?

    var body: some View {
        IosScreen {
            notice
                .padding(.vertical, ThemeSpace.page)
                .padding(.horizontal, ThemeSpace.edge)
                .frame(maxWidth: .infinity, maxHeight: .infinity)
        }
        .failureAlert($details)
        .countsLayout(countsBody)
    }
}
