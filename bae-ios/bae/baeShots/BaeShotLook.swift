import BaeKit
import SwiftUI
import UIKit

/// bae's look in a shot, as the boards draw: dark, Midnight, Pink, on the
/// screen's background.
@MainActor
struct BaeShotLook: ShotLook {
    func dress(_ view: AnyView, framedAs frame: ShotFrame) -> any ShotDressing {
        BaeShotDressing(
            rootView: AnyView(
                view
                    .frame(maxWidth: .infinity, maxHeight: .infinity)
                    .background(Theme.background)
                    .appearance(mode: .dark, accent: .pink, tone: .midnight)
            )
        )
    }
}

@MainActor
private struct BaeShotDressing: ShotDressing {
    let rootView: AnyView

    func dress(_ window: UIWindow) {
        window.overrideUserInterfaceStyle = .dark
    }
}
