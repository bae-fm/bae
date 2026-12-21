import BaeKit
import SwiftUI

@testable import IosComponents
@testable import ShotScenes
@testable import ShotsHarness

extension ShotScene {
    /// `IosPinField` with two of four digits typed: at rest, with the focus,
    /// after a wrong code, off, and off while pairing.
    static let iosPinFieldScenes: [ShotScene] = [
        pinField("ios.component.pin-field.normal", focused: false),
        pinField("ios.component.pin-field.focused"),
        pinField(
            "ios.component.pin-field.error",
            error: Text("That PIN did not match.")
        ),
        pinField("ios.component.pin-field.off", off: true, focused: false),
        pinField(
            "ios.component.pin-field.waiting",
            waiting: Text("Pairing…"),
            off: true,
            focused: false
        ),
    ]

    private static func pinField(
        _ id: String,
        error: Text? = nil,
        waiting: Text? = nil,
        off: Bool = false,
        focused: Bool = true
    ) -> ShotScene {
        ShotScene(id: id, frame: .component) {
            let field = PinFieldPreview(
                error: error,
                waiting: waiting,
                off: off,
                startsFocused: focused
            )
            return focused ? ShotStage(focusing: field) : ShotStage(field)
        }
    }
}

private struct PinFieldPreview: View {
    let error: Text?
    let waiting: Text?
    let off: Bool
    let startsFocused: Bool

    @FocusState
    private var focused: Bool

    var body: some View {
        IosPinField(
            code: .constant("48"),
            digits: 4,
            label: Text("PIN"),
            focus: $focused,
            error: error,
            waiting: waiting,
            off: off
        )
        .onAppear { focused = startsFocused }
    }
}
