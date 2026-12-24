import BaeKit
import BaeKitServices
import BaeKitViews
import MacServices
import OSLog
import SwiftUI

/// The person page's menu: edit the person, or merge them with another.
struct MacLibraryPersonMenu: MacMenuPart, Equatable {
    let reader: PersonPageReader
    let reads: PersonEditorReads
    let uiStore: UiStore

    nonisolated static func == (lhs: Self, rhs: Self) -> Bool {
        lhs.reader === rhs.reader && lhs.reads === rhs.reads
            && lhs.uiStore === rhs.uiStore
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
            MacLibraryPersonEdit(
                personId: head.personId,
                headReader: headReader,
                onClose: close
            )
            .background(Theme.surfaceElevated)
        }
    }

    @MainActor
    private func merge() {
        let headReader = reader.headReader
        guard let head = headReader.value else {
            personDisappeared()
            return
        }
        let reads = reads
        uiStore.presentSheet { close in
            MacLibraryPersonMerge(
                personId: head.personId,
                headReader: headReader,
                reads: reads,
                onClose: close
            )
        }
    }

    @MainActor
    private func personDisappeared() {
        let detail = "The person disappeared while the menu was open."
        Logger.bae("MacLibraryPersonMenu").warning("\(detail)")
        uiStore.showError(
            BridgeError.Diagnostic(category: .changedMeanwhile, detail: detail)
        )
    }
}
