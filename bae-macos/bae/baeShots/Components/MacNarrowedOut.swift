import BaeKit
import SwiftUI

@testable import bae

extension ShotScene {
    static let macNarrowedOutScenes: [ShotScene] = [
        narrowedOutScene(
            "mac.component.narrowed-out.closed",
            isExpanded: false
        ),
        narrowedOutScene("mac.component.narrowed-out.shown", isExpanded: true),
    ]

    private static func narrowedOutScene(
        _ id: String,
        isExpanded: Bool
    ) -> ShotScene {
        component(id, width: 344, height: 40) {
            NarrowedOutDisclosure(
                count: 3,
                isExpanded: .constant(isExpanded)
            )
        }
    }
}
