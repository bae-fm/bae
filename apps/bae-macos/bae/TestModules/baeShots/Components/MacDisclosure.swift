import AppKit
import BaeKit
import BaeKitViews
import SwiftUI

@testable import MacComponents
@testable import SettingsWindow
@testable import ShotStaging
@testable import ShotsHarness
@testable import baeAppTestSupport

extension ShotScene {
    /// `MacDisclosure` in a settings form.
    public static let macDisclosureScenes: [ShotScene] = [
        component("mac.component.disclosure.closed", height: 90) {
            ShotForm {
                MacDisclosure {
                } label: {
                    Text("Advanced")
                }
            }
        },
        openDisclosure(),
    ]

    /// The disclosure after a click on its label, which opens it.
    private static func openDisclosure() -> ShotScene {
        let shot = OpenDisclosureShot()
        return component(
            "mac.component.disclosure.open",
            height: 170,
            isDrawn: shot.isDrawn(in:)
        ) {
            ShotForm {
                MacDisclosure {
                    MacRow("Bit depth") {
                        MacPopUpButton("Bit depth", selection: .constant(16)) {
                            MacPopUpOption(verbatim: "16-bit", value: 16)
                        }
                        .fixedSize()
                    }
                    SettingToggleRow(
                        title: "Keep the pregap",
                        isOn: false,
                        set: { _ in }
                    )
                } label: {
                    Text("Advanced")
                }
            }
        }
    }
}

/// Clicks the disclosure's label once in each drawing of the scene, and waits
/// for its rows.
@MainActor
private final class OpenDisclosureShot {
    /// The host of the drawing whose label was clicked.
    private weak var clicked: NSView?

    func isDrawn(in host: NSView) -> Bool {
        guard let window = host.window,
            let nodes = try? AccessibilityTree.layerNodes(in: window)
        else { return false }
        if clicked === host {
            return nodes.contains { $0.controlName == "Bit depth" }
        }
        guard let label = nodes.first(where: { $0.controlName == "Advanced" })
        else { return false }
        do {
            try HostedInput.click(label, in: window)
        }
        catch {
            preconditionFailure("Cannot open the disclosure: \(error)")
        }
        clicked = host
        return false
    }
}
