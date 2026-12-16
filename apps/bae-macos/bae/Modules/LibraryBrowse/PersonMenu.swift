import BaeKit
import BaeKitViews
import MacServices
import SwiftUI

/// The person page's menu: edit the person, or merge them with another.
struct PersonMenu: MacMenuPart, Equatable {
    let reader: PersonPageReader
    let uiStore: UiStore

    static func == (first: Self, second: Self) -> Bool {
        first.reader === second.reader && first.uiStore === second.uiStore
    }

    @MacMenuBuilder
    var entries: [MacMenuEntry] {
        MacMenuItem("Edit…") { MainActor.assumeIsolated { edit() } }
        MacMenuItem("Merge…") { MainActor.assumeIsolated { merge() } }
    }

    @MainActor
    private func edit() {
        let headReader = reader.headReader
        guard let head = headReader.value else { return }
        uiStore.presentSheet { close in
            MacPersonEditor(
                personId: head.personId,
                headReader: headReader,
                onClose: close
            )
            .background(Theme.surfaceElevated)
        }
    }

    @MainActor
    private func merge() {
        guard let head = reader.head else { return }
        uiStore.presentSheet { close in
            MacPersonMerge(
                personId: head.personId,
                personName: head.name,
                onClose: close
            )
        }
    }
}
