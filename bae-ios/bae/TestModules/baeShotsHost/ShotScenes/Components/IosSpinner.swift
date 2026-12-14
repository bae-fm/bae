import SwiftUI

@testable import IosComponents
@testable import ShotScenes
@testable import ShotsHarness

extension ShotScene {
    /// `IosSpinner`, alone and with the words of its wait.
    static let iosSpinnerScenes: [ShotScene] = [
        component("ios.component.spinner.alone") {
            IosSpinner()
        },
        component("ios.component.spinner.with-words") {
            IosSpinner(Text("Leaving the library…"))
        },
    ]
}
