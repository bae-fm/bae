import SwiftUI

extension ShotScene {
    /// The iOS components (`ios.component.<thing>.<state>`), each state a row
    /// of the component's `preview.html`, drawn at the row's size. Each
    /// component keeps its scenes in its capture file,
    /// `Components/<Component>.swift`.
    static let componentScenes: [ShotScene] =
        [
            iosAlertScenes,
            iosButtonScenes,
            iosContentUnavailableScenes,
            iosListScenes,
            iosListHeadingScenes,
            iosNavBarScenes,
            iosProgressScenes,
            iosPullDownButtonScenes,
            iosRowScenes,
            iosScreenScenes,
            iosSectionScenes,
            iosSegmentedControlScenes,
            iosSheetScenes,
            iosSpinnerScenes,
            iosSwitchScenes,
            iosTextFieldScenes,
        ]
        .flatMap { $0 }

    /// The component scene `id`, which draws `view` at its preview row's
    /// size.
    static func component<Content: View>(
        _ id: String,
        @ViewBuilder _ view: @escaping @MainActor () -> Content
    ) -> ShotScene {
        ShotScene(id: id, frame: .component) { ShotStage(view()) }
    }
}
