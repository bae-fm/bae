import BaeKit
import SwiftUI
import UIKit

@testable import ShotsHarness

/// bae's look in a shot, as the boards draw: dark, Midnight, Pink, on the
/// screen's background, with time stopped at `clock`, so the logo holds
/// still and a time reads the same in every shot.
@MainActor
struct BaeShotLook: ShotLook {
    /// The moment every shot is drawn at, which the Mac's shots draw at too.
    static let clock = Date(timeIntervalSince1970: 1_800_000_000)

    func dress(_ view: AnyView, framedAs frame: ShotFrame) -> any ShotDressing {
        BaeShotDressing(
            rootView: AnyView(
                view
                    .frame(maxWidth: .infinity, maxHeight: .infinity)
                    .background(Theme.background)
                    .appearance(mode: .dark, accent: .pink, tone: .midnight)
                    .environment(\.clockNow, Self.clock)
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
