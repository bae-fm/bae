import BaeKit
import BaeKitServices
import Observation

/// What the window asks the store to list: the segment chosen, the table's
/// sort and what the filter field holds, which narrows the list to the
/// releases whose album library search finds.
///
/// Each change of the three asks for its list as it is set. SwiftUI runs a
/// view's `onChange` only a few times in one display frame and drops the later
/// changes, so of letters that arrive together the last would not reach the
/// list.
@MainActor
@Observable
final class StorageListQuery {
    var filter: BridgeStorageFilter {
        didSet {
            if filter != oldValue { ask() }
        }
    }
    var sort = BridgeStorageSort(field: .albumTitle, direction: .ascending) {
        didSet {
            if sort != oldValue { ask() }
        }
    }
    var search: String {
        didSet {
            if search != oldValue { ask() }
        }
    }

    /// The store once the window opens the list.
    @ObservationIgnored
    private var store: StorageManagerStore?

    init(filter: BridgeStorageFilter, search: String) {
        self.filter = filter
        self.search = search
    }

    /// Open the list in `store`.
    func open(in store: StorageManagerStore) {
        self.store = store
        ask()
    }

    /// Ask for the list as it now stands.
    private func ask() {
        store?.update(filter: filter, sort: sort, search: search)
    }
}
