import BaeKit
import BaeKitViews
import SwiftUI

@testable import MacComponents
@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    /// `MacSheet`, one shot for each row of its preview.
    public static var macSheetScenes: [ShotScene] {
        [
            // A real sheet is a window of its own, which a component's shot of
            // its view alone leaves out, so these rows are shot in a window the
            // size of the row's cell on the preview.
            ShotScene(
                id: "mac.component.sheet.default",
                size: sheetRowSize,
                frame: .window(title: "bae", titleBar: .hidden)
            ) {
                attachedCloudHomeSheet()
            },
            ShotScene(
                id: "mac.component.sheet.large",
                size: largeRowSize,
                frame: .window(title: "bae", titleBar: .hidden)
            ) {
                ShotStage(
                    OverWindow.attachedSheet(
                        largeSheet(),
                        over: Rectangle().fill(Theme.background)
                    )
                )
                .awaitingSheet()
            },
            ShotScene(
                id: "mac.component.sheet.nested",
                size: sheetRowSize,
                frame: .window(title: "bae", titleBar: .hidden)
            ) {
                ShotStage(
                    OverWindow.attachedSheet(
                        largeSheet()
                            .sheet(isPresented: .constant(true)) {
                                cloudHomeSheet()
                            },
                        over: Rectangle().fill(Theme.background)
                    )
                )
                .awaitingSheetOnSheet()
            },
            component(
                "mac.component.sheet.without-scrim",
                width: 600,
                height: 240
            ) {
                MacSheet("Set up a cloud home", width: 460) {
                    PreviewSlot("Content")
                } footer: {
                    MacSheetFooter {
                        MacButton("Cancel") {}
                        MacButton("Set up", kind: .primary) {}
                    }
                }
                // The board's sheet hangs 36 points under the top of its row,
                // as one dropped from a window's title bar does.
                .padding(.top, 36)
            },
        ]
    }

    /// The cell of the sheet's preview rows with a scrim: as wide as the
    /// preview's column, 240 points tall.
    private static let sheetRowSize = CGSize(width: 874, height: 240)

    /// The cloud home sheet attached to a window drawn in the background
    /// colour, as the default row shows it.
    @MainActor
    private static func attachedCloudHomeSheet() -> ShotStage {
        ShotStage(
            OverWindow.attachedSheet(
                cloudHomeSheet(),
                over: Rectangle().fill(Theme.background)
            )
        )
        .awaitingSheet()
    }

    /// The cell of the large row: 300 points tall.
    private static let largeRowSize = CGSize(width: 874, height: 300)

    /// The default row's sheet as a large sheet: its content at a fixed size,
    /// with no title and no padding.
    private static func largeSheet() -> some View {
        VStack(spacing: 0) {
            PreviewSlot("Content")
            cloudHomeFooter()
        }
        .frame(width: 460, height: 200, alignment: .top)
        .background(Theme.surfaceElevated)
    }

    /// The sheet the default row shows.
    private static func cloudHomeSheet() -> some View {
        MacSheet("Set up a cloud home", width: 460) {
            PreviewSlot("Content")
        } footer: {
            cloudHomeFooter()
        }
    }

    /// The buttons of the cloud home sheet.
    private static func cloudHomeFooter() -> some View {
        MacSheetFooter {
            MacButton("Cancel") {}
            MacButton("Set up", kind: .primary) {}
        }
    }
}
