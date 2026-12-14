import BaeKit
import BaeKitViews
import SwiftUI

@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    /// `MacAlert`, one shot for each row of its preview. Every row asks the
    /// same question; only the centred row's words are short, as its state
    /// needs.
    public static let macAlertScenes: [ShotScene] = [
        ShotScene(
            id: "mac.component.alert.two-buttons",
            size: CGSize(width: 874, height: 300),
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            alertStage(
                title,
                message: message,
                [
                    MacAlertButton("Remove"),
                    MacAlertButton("Cancel", role: .cancel),
                ]
            )
        },
        ShotScene(
            id: "mac.component.alert.destructive",
            size: CGSize(width: 874, height: 300),
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            alertStage(
                title,
                message: message,
                [
                    MacAlertButton("Remove", role: .destructive),
                    MacAlertButton("Cancel", role: .cancel),
                ]
            )
        },
        ShotScene(
            id: "mac.component.alert.centred",
            size: CGSize(width: 874, height: 260),
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            alertStage(
                "Remove Home music?",
                message: "It stays in the cloud.",
                removeOrCancel
            )
        },
        ShotScene(
            id: "mac.component.alert.stacked",
            size: CGSize(width: 874, height: 360),
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            alertStage(
                title,
                message: message,
                [
                    MacAlertButton("Remove"),
                    MacAlertButton("Delete"),
                    MacAlertButton("Cancel", role: .cancel),
                ]
            )
        },
        ShotScene(
            id: "mac.component.alert.label-too-wide",
            size: CGSize(width: 874, height: 320),
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            alertStage(
                title,
                message: message,
                [
                    MacAlertButton("Remove from this Mac only"),
                    MacAlertButton("Cancel", role: .cancel),
                ]
            )
        },
        ShotScene(
            id: "mac.component.alert.suppression",
            size: CGSize(width: 874, height: 340),
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            alertStage(
                title,
                message: message,
                suppression: .init(
                    "Do not show this again",
                    isOn: .constant(false)
                ),
                removeOrCancel
            )
        },
        ShotScene(
            id: "mac.component.alert.details",
            size: CGSize(width: 874, height: 380),
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            alertStage(
                title,
                message: message,
                details: .init(
                    copyText: "SqliteFailure(DatabaseBusy)\ndatabase is locked",
                    causes: "SqliteFailure(DatabaseBusy)\ndatabase is locked"
                ),
                removeOrCancel
            )
        },
    ]

    /// The question every row asks but the centred one.
    private static let title = "Remove Home music from this Mac?"
    private static let message =
        "The library will remain in the cloud and on your other devices."

    /// The default Remove beside Cancel.
    private static var removeOrCancel: [MacAlertButton] {
        [MacAlertButton("Remove"), MacAlertButton("Cancel", role: .cancel)]
    }

    /// The stage of one row of the preview: the alert as the app shows it,
    /// a sheet on a window drawn in the background colour. A real alert is a
    /// window of its own, which a component's shot of a view alone leaves
    /// out, so each row is shot in a window the size of the row's cell on the
    /// preview: as wide as the preview's column, as tall as the row.
    private static func alertStage(
        _ title: String,
        message: String,
        details: MacAlertWords.Details? = nil,
        suppression: MacAlertWords.Suppression? = nil,
        _ buttons: [MacAlertButton]
    ) -> ShotStage {
        ShotStage(
            OverWindow.alert(
                (
                    MacAlertWords(
                        title,
                        message: message,
                        details: details,
                        suppression: suppression
                    ),
                    buttons
                ),
                over: Rectangle().fill(Theme.background)
            )
        )
        .awaitingAlert()
    }
}
