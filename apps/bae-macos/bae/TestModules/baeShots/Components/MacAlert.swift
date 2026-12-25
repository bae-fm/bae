import BaeKit
import BaeKitViews
import SwiftUI

@testable import ShotStaging
@testable import ShotsHarness
@testable import baeAppTestSupport

extension ShotScene {
    /// `MacAlert`, one shot for each row of its preview. Every row asks the
    /// same question; only the centred row's words are short, as its state
    /// needs.
    public static let macAlertScenes: [ShotScene] = [
        ShotScene(
            id: "mac.component.alert.two-buttons",
            size: windowSize,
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
            size: windowSize,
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
            size: windowSize,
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
            size: windowSize,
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
            size: windowSize,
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
            id: "mac.component.alert.long-message",
            // The alert is taller than the other rows', and in a window that
            // is little taller than the alert its glass shows the capture's
            // backdrop.
            size: CGSize(width: windowSize.width, height: 800),
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            alertStage(
                title,
                message: Array(repeating: message, count: 20)
                    .joined(separator: "\n"),
                removeOrCancel
            )
            .hidingAlertScrollBar()
        },
        ShotScene(
            id: "mac.component.alert.suppression",
            size: windowSize,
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
            size: windowSize,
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

    /// The size of the window of each row's cell on the preview: as wide as
    /// the preview's column, and as tall as the Storage Manager's board. The
    /// alert's glass blurs what lies past the edges of a window that is little
    /// taller than the alert, so in such a window the glass shows the
    /// capture's backdrop.
    private static let windowSize = CGSize(width: 874, height: 660)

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
    /// out, so each row is shot in a window of `windowSize`.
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

extension ShotStage {
    /// This stage, drawn once its alert's scrolling message has no scroll bar.
    /// The bar flashes as the alert opens, and the board shows the alert at
    /// rest.
    fileprivate func hidingAlertScrollBar() -> ShotStage {
        ShotStage(view, isReady: isReady) { host in
            guard isDrawn(host),
                let scroll = host.window?.attachedSheet?.contentView?
                    .firstDescendant(ofType: NSScrollView.self)
            else { return false }
            guard scroll.hasVerticalScroller else { return true }
            scroll.hasVerticalScroller = false
            return false
        }
    }
}
