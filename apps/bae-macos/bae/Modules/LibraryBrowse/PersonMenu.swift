import BaeKit
import BaeKitViews
import MacServices
import OSLog
import SwiftUI

/// The person page's menu: edit the person, or merge them with another.
struct PersonMenu: MacMenuPart, Equatable {
    let reader: PersonPageReader
    let uiStore: UiStore

    nonisolated static func == (lhs: Self, rhs: Self) -> Bool {
        lhs.reader === rhs.reader && lhs.uiStore === rhs.uiStore
    }

    @MacMenuBuilder
    var entries: [MacMenuEntry] {
        MacMenuItem("Edit…") { MainActor.assumeIsolated { edit() } }
        MacMenuItem("Merge…") { MainActor.assumeIsolated { merge() } }
    }

    @MainActor
    private func edit() {
        let headReader = reader.headReader
        guard let head = headReader.value else {
            personDisappeared()
            return
        }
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
        guard let head = reader.head else {
            personDisappeared()
            return
        }
        uiStore.presentSheet { close in
            MacPersonMerge(
                personId: head.personId,
                personName: head.name,
                onClose: close
            )
        }
    }

    @MainActor
    private func personDisappeared() {
        let detail = "The person disappeared while the menu was open."
        Logger.bae("PersonMenu").warning("\(detail)")
        uiStore.showError(
            BridgeError.Diagnostic(category: .changedMeanwhile, detail: detail)
        )
    }
}
