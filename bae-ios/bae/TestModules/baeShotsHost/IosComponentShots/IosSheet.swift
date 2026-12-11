import BaeKit
import SwiftUI

@testable import IosComponents
@testable import ShotScenes
@testable import ShotsHarness

extension ShotScene {
    /// `IosSheet` with a field, as the system's sheet presents it over the
    /// dimmed screen: a task, its action off, Done, and a full-height sheet.
    static let iosSheetScenes: [ShotScene] = [
        component("ios.component.sheet.task") {
            partialSheet(end: .action(Text("Create"), off: false) {})
        },
        component("ios.component.sheet.action-off") {
            partialSheet(end: .action(Text("Create"), off: true) {})
        },
        component("ios.component.sheet.done") {
            partialSheet(end: .done)
        },
        component("ios.component.sheet.full") {
            fullSheet(end: .action(Text("Create"), off: false) {})
        },
    ]

    /// The sheet's height in its preview row.
    private static var sheetHeight: CGFloat { 360 }

    /// The share of its size at which the system draws a partial-height
    /// sheet on a 402-point screen: laid out as wide as the screen, drawn
    /// between its 8-point insets.
    private static var partialScale: CGFloat { 386.0 / 402.0 }

    /// The New playlist sheet ending in `end`, 360 points tall, as the
    /// system presents a partial-height sheet: scaled, inset from the foot
    /// and sides of the scrim, with every corner rounded.
    private static func partialSheet(end: IosSheetEnd) -> some View {
        ZStack(alignment: .bottom) {
            Theme.scrim
            newPlaylist(end: end)
                .frame(width: 402, height: sheetHeight / partialScale)
                .scaleEffect(partialScale)
                .frame(width: 402 * partialScale, height: sheetHeight)
                .background(Theme.background, in: .rect(cornerRadius: ThemeRadius.panel))
                .padding(.bottom, ThemeSpace.related)
        }
    }

    /// The New playlist sheet ending in `end`, 360 points tall at the foot
    /// of the scrim, as the system presents a full-height sheet, on the
    /// background and with the corners the sheet asks the presentation for.
    private static func fullSheet(end: IosSheetEnd) -> some View {
        ZStack(alignment: .bottom) {
            Theme.scrim
            newPlaylist(end: end)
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

    private static func newPlaylist(end: IosSheetEnd) -> some View {
        IosSheet(Text("New playlist"), end: end) {
            IosSection {
                IosList {
                    IosTextField(text: .constant(""), placeholder: Text("Name"))
                }
            }
        }
    }
}
