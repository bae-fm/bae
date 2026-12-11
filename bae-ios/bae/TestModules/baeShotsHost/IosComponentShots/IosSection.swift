import SwiftUI

@testable import IosComponents
@testable import ShotScenes
@testable import ShotsHarness

extension ShotScene {
    /// `IosSection` around a list of one row: with its title and note, its
    /// title alone, neither, and flush.
    static let iosSectionScenes: [ShotScene] = [
        component("ios.component.section.title-and-note") {
            IosSection(
                Text("Library"),
                note: Text("Where this iPhone keeps the library’s files.")
            ) {
                storageList
            }
        },
        component("ios.component.section.title") {
            IosSection(Text("Library")) { storageList }
        },
        component("ios.component.section.no-title") {
            IosSection { storageList }
        },
        component("ios.component.section.flush") {
            IosSection(Text("Library"), flush: true) { storageList }
        },
    ]

    private static var storageList: some View {
        IosList { IosRow(Text("Storage"), press: .opens {}) }
    }
}
