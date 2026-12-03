import SwiftUI
import UniformTypeIdentifiers

/// What a list row carries while the person moves it: its entry's id, which
/// never leaves the app. A list draws the row with `entryDrag` and takes the
/// drop with `onInsert(of: IosEntryDrag.types)`, so a row's track menu, which
/// a long press opens, and its move share that press: UIKit lifts the row
/// into the move when the finger moves while the menu is up.
enum IosEntryDrag {
    static let types = [UTType(exportedAs: "fm.bae.entry-move")]

    /// The entry ids in the providers a list received from a drop.
    static func ids(_ providers: [NSItemProvider]) async -> [String] {
        var ids: [String] = []
        for provider in providers {
            let data = try? await provider.loadDataRepresentation(
                forTypeIdentifier: types[0].identifier
            )
            if let data, let id = String(data: data, encoding: .utf8) {
                ids.append(id)
            }
        }
        return ids
    }
}

extension View {
    /// Lets the person lift this row, the one of entry `id`, to move it;
    /// `enabled` is false on a list the person may not reorder.
    @ViewBuilder
    func entryDrag(_ id: String, enabled: Bool = true) -> some View {
        if enabled {
            onDrag {
                let provider = NSItemProvider()
                provider.registerDataRepresentation(
                    forTypeIdentifier: IosEntryDrag.types[0].identifier,
                    visibility: .ownProcess
                ) { done in
                    done(Data(id.utf8), nil)
                    return nil
                }
                return provider
            }
        }
        else {
            self
        }
    }
}
