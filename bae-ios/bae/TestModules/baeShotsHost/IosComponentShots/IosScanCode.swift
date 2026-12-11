import SwiftUI

@testable import IosComponents
@testable import ShotScenes
@testable import ShotsHarness

extension ShotScene {
    /// `IosScanCode` with a code for another device, Copy code and Share.
    static let iosScanCodeScenes: [ShotScene] = [
        component("ios.component.scan-code.default") {
            IosScanCode(
                Text(verbatim: "Scan or enter the code on their device."),
                qr: "CVI1-ABCDEFGHIJKLMNOPQRSTUVWXYZ234567"
            ) {
                IosButton(Text("Copy code"), icon: "doc.on.doc", kind: .plain) {}
                IosButton(Text("Share"), icon: "square.and.arrow.up", kind: .plain) {}
            }
        }
    ]
}
