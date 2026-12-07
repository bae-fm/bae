import BaeKit
import SwiftUI

@testable import baeViews

extension ShotScene {
    /// `IosSheet` with a field, as the system's sheet presents it over the
    /// dimmed screen: a task, its action off, Done, and a full-height sheet.
    static let iosSheetScenes: [ShotScene] = [
        component("ios.component.sheet.task") {
            sheet(end: .action(Text("Create"), off: false) {})
        },
        component("ios.component.sheet.action-off") {
            sheet(end: .action(Text("Create"), off: true) {})
        },
        component("ios.component.sheet.done") {
            sheet(end: .done)
        },
        component("ios.component.sheet.full") {
            sheet(end: .action(Text("Create"), off: false) {})
        },
    ]

    /// The sheet's height in its preview row.
    private static var sheetHeight: CGFloat { 360 }

    /// The New playlist sheet ending in `end`, 360 points tall at the foot
    /// of the scrim, on the background and with the corners the sheet asks
    /// the system's presentation for.
    private static func sheet(end: IosSheetEnd) -> some View {
        ZStack(alignment: .bottom) {
            Theme.scrim
            IosSheet(Text("New playlist"), end: end) {
                IosSection {
                    IosList {
                        IosTextField(text: .constant(""), placeholder: Text("Name"))
                    }
                }
            }
            .frame(height: sheetHeight)
            .background(
                Theme.background,
                in: .rect(
                    topLeadingRadius: ThemeRadius.panel,
                    topTrailingRadius: ThemeRadius.panel
                )
            )
        }
    }
}
