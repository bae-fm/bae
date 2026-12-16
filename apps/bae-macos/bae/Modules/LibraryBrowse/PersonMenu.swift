import BaeKit
import BaeKitViews
import MacServices
import SwiftUI

/// The person page's menu: edit the person, or merge them with another.
struct PersonMenu: MacMenuPart, Equatable {
    let personId: String
    let reader: PersonPageReader
    let uiStore: UiStore

    static func == (first: Self, second: Self) -> Bool {
        first.personId == second.personId && first.reader === second.reader
            && first.uiStore === second.uiStore
    }

    @MacMenuBuilder
    var entries: [MacMenuEntry] {
        MacMenuItem("Edit…") { MainActor.assumeIsolated { edit() } }
        MacMenuItem("Merge…") { MainActor.assumeIsolated { merge() } }
    }

    @MainActor
    private func edit() {
        uiStore.presentSheet { close in
            MacPersonEditor(personId: personId, onClose: close)
                .background(Theme.surfaceElevated)
        }
    }

    @MainActor
    private func merge() {
        guard let name = reader.head?.name else { return }
        uiStore.presentSheet { close in
            MacPersonMerge(
                personId: personId,
                personName: name,
                onClose: close
            )
        }
    }
}
