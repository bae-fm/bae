import BaeKit
import BaeKitConcurrency
import BaeKitStore
import Foundation
import Observation
import os.log

private let storageStoreLogger = Logger.bae("StorageManagerStore")

@MainActor
@Observable
public final class StorageManagerStore {
    /// A list with the sort, filter and search text it reads.
    private struct ShownList {
        let list: StorageList
        let sort: BridgeStorageSort
        let filter: BridgeStorageFilter
        let search: String
    }

    /// The list on screen, `nil` until the first one's reads answer. Each
    /// read about its releases passes its sort, filter and search to core.
    private var shown: ShownList?
    public var list: StorageList? { shown?.list }
    /// The upload queue, by its read's last answer: `nil` while it holds no
    /// file, and until the read answers.
    public private(set) var uploadQueue: BridgeUploadQueueRun?
    /// The download queue, by its read's last answer: `nil` while it holds no
    /// work, and until the read answers.
    public private(set) var downloadQueue: BridgeReleaseQueueRun?
    /// The export and save queue, by its read's last answer: `nil` while it
    /// holds no work, and until the read answers.
    public private(set) var outputQueue: BridgeReleaseQueueRun?
    /// Core's last answer for the selection: which selected releases the list
    /// holds, wherever in the list they sit, with the storage actions every
    /// one of them allows, and whether Cancel is the only action one of them
    /// offers.
    private var answer: BridgeStorageSelection?
    #if os(macOS)
        /// What the inspector asks core about: the releases selected, in the
        /// list on screen. `nil` before the first list shows. It changes only
        /// when one of its parts does, so a new sort runs no view that reads
        /// it.
        public private(set) var inspectorRequest: BridgeStorageInspectorRequest?
    #endif

    @ObservationIgnored
    private let library: Library
    @ObservationIgnored
    private let onError: (any Error) -> Void
    private let rebuildTask = CancellableTaskSlot()
    /// Advances when the person asks for another list and when the list on
    /// screen changes, so that an answer that depends on the list's order,
    /// asked for before then, is dropped.
    @ObservationIgnored
    private var generation = 0
    /// Advances as `generation` does, but not for a list that only sorts the
    /// same releases another way, so that Select All's answer, which no order
    /// changes, is dropped only when the releases may differ.
    @ObservationIgnored
    private var releasesGeneration = 0
    /// Which of the selection the list holds, read live for the list
    /// shown: a new filter or search opens another.
    @ObservationIgnored
    private var selectionQuery: StorageSelectionQuery?
    @ObservationIgnored
    private var selectionDeliveries:
        ScreenSubscription<PulledValues<BridgeStorageSelection>>?
    /// The queues' live reads, one for each queue, opened by the first
    /// `update` and kept until `cancel`.
    @ObservationIgnored
    private var uploadQueueDeliveries:
        ScreenSubscription<PulledValues<BridgeUploadQueueRun?>>?
    @ObservationIgnored
    private var downloadQueueDeliveries:
        ScreenSubscription<PulledValues<BridgeReleaseQueueRun?>>?
    @ObservationIgnored
    private var outputQueueDeliveries:
        ScreenSubscription<PulledValues<BridgeReleaseQueueRun?>>?
    /// The releases selected in the list. The store asks the selection read
    /// which of them the list holds.
    @ObservationIgnored
    private var selection: Set<String> = []

    public init(
        library: Library,
        onError: @escaping (any Error) -> Void
    ) {
        self.library = library
        self.onError = onError
    }

    /// Show the list under `filter`, `sort` and the `search` text, which
    /// core reads as library search reads its query; blank text narrows
    /// nothing. The list on screen stays until the new one's reads answer.
    public func update(
        filter: BridgeStorageFilter,
        sort: BridgeStorageSort,
        search: String
    ) {
        countAnotherList(filter: filter, search: search)
        openQueues()
        let next = ShownList(
            list: StorageList(
                queries: library.storageManagerReads.storageList(
                    sort,
                    filter,
                    search
                ),
                onError: onError
            ),
            sort: sort,
            filter: filter,
            search: search
        )
        rebuildTask.replace { [weak self] in
            await next.list.load(replacing: self?.list)
            guard !Task.isCancelled, let self else {
                next.list.cancel()
                return
            }
            show(next)
        }
    }

    /// Put `next` on screen in place of the list shown, and open the selection
    /// read for its filter and search, so that the selection and each read
    /// about the releases answer for the rows the person sees. A sort changes
    /// no release the list holds, so the selection read and its answer stay
    /// through it.
    private func show(_ next: ShownList) {
        let sameReleases = countAnotherList(
            filter: next.filter,
            search: next.search
        )
        let old = list
        shown = next
        old?.cancel()
        updateInspectorRequest()
        if !sameReleases {
            openSelection(filter: next.filter, search: next.search)
        }
    }

    /// Advance the generations for another list, under `filter` and `search`.
    /// Returns whether it has the releases of the list on screen.
    @discardableResult
    private func countAnotherList(
        filter: BridgeStorageFilter,
        search: String
    ) -> Bool {
        let sameReleases =
            shown?.filter == filter && shown?.search == search
        generation += 1
        if !sameReleases { releasesGeneration += 1 }
        return sameReleases
    }

    /// Ask which of `selection` the list holds.
    public func select(_ selection: Set<String>) {
        self.selection = selection
        updateInspectorRequest()
        setSelected()
    }

    private func updateInspectorRequest() {
        #if os(macOS)
            let request = shown.map {
                BridgeStorageInspectorRequest(
                    filter: $0.filter,
                    search: $0.search,
                    selected: selection.sorted()
                )
            }
            if request != inspectorRequest { inspectorRequest = request }
        #endif
    }

    private func openQueues() {
        guard uploadQueueDeliveries == nil else { return }
        uploadQueueDeliveries = ScreenSubscription(
            library.storageManagerReads.storageUploadQueue(),
            onValue: { [weak self] queue in self?.uploadQueue = queue },
            onError: { [weak self] error in self?.onError(error) }
        )
        downloadQueueDeliveries = ScreenSubscription(
            library.storageManagerReads.storageDownloadQueue(),
            onValue: { [weak self] queue in self?.downloadQueue = queue },
            onError: { [weak self] error in self?.onError(error) }
        )
        outputQueueDeliveries = ScreenSubscription(
            library.storageManagerReads.storageOutputQueue(),
            onValue: { [weak self] queue in self?.outputQueue = queue },
            onError: { [weak self] error in self?.onError(error) }
        )
    }

    /// Read the selection under `filter` and `search`, from the next
    /// value on: core answers for the filter and search of the list on
    /// screen.
    private func openSelection(filter: BridgeStorageFilter, search: String) {
        selectionDeliveries?.stop()
        answer = nil
        let query = library.storageManagerReads.storageSelection(filter, search)
        selectionQuery = query
        selectionDeliveries = ScreenSubscription(
            query.values,
            onValue: { [weak self] value in
                self?.answer = value
            },
            onError: { [weak self] error in self?.onError(error) }
        )
        setSelected()
    }

    private func setSelected() {
        do {
            try selectionQuery?.setSelected(Array(selection))
        }
        catch {
            onError(error)
        }
    }

    /// Core's answer, when it is for `selection` and not for an earlier
    /// one: the releases the list holds among `selection`, the
    /// storage actions every one allows, and whether Cancel is the only
    /// action one of them offers. `nil` while core's answer is for other
    /// releases.
    public func answered(
        for selection: Set<String>
    ) -> BridgeStorageSelection? {
        guard let answer, Set(answer.asked) == selection else { return nil }
        return answer
    }

    /// End the reads and drop the list, so that the next `update` reads a
    /// first list.
    public func cancel() {
        generation += 1
        releasesGeneration += 1
        selection = []
        answer = nil
        rebuildTask.cancel()
        list?.cancel()
        shown = nil
        updateInspectorRequest()
        selectionDeliveries?.stop()
        selectionDeliveries = nil
        selectionQuery = nil
        uploadQueueDeliveries?.stop()
        uploadQueueDeliveries = nil
        downloadQueueDeliveries?.stop()
        downloadQueueDeliveries = nil
        outputQueueDeliveries?.stop()
        outputQueueDeliveries = nil
    }
}

/// What core reads about the list on screen, for a selection gesture.
extension StorageManagerStore {
    /// The releases the list, as core reads it now, shows from the release
    /// `from` to the release `to`, both included: what a Shift gesture
    /// selects. `nil` as `askAboutShownList` says.
    public func idsBetween(from: String, to: String) async -> [String]? {
        await askAboutShownList { shown in
            try await library.storageManagerReads.storageIdsBetween(
                shown.sort,
                shown.filter,
                shown.search,
                from,
                to
            )
        }
    }

    #if os(macOS)
        /// The release an arrow key picks in the list, as core reads it now,
        /// moving from `releaseIds` down the list, or up it when `upward`; when
        /// the list shows none of them, the first release at or past the position
        /// `top`. `nil` when there is none, and as `askAboutShownList` says.
        public func releaseBeside(
            _ releaseIds: [String],
            top: Int,
            upward: Bool
        ) async -> BridgeStorageListRelease? {
            await askAboutShownList { shown in
                try await library.storageManagerReads.storageReleaseBeside(
                    shown.sort,
                    shown.filter,
                    shown.search,
                    releaseIds,
                    UInt64(top),
                    upward
                )
            }
        }

        /// What Shift with an arrow key changes in a selection of the list, as
        /// core reads it now: the release `releaseBeside` answers, the releases
        /// from `anchor` to it, and the release the key leaves. `nil` when there
        /// is no release to pick, and as `askAboutShownList` says.
        public func extendBeside(
            _ releaseIds: [String],
            anchor: String?,
            top: Int,
            upward: Bool
        ) async -> BridgeStorageListExtension? {
            await askAboutShownList { shown in
                try await library.storageManagerReads.storageExtendBeside(
                    shown.sort,
                    shown.filter,
                    shown.search,
                    releaseIds,
                    anchor,
                    UInt64(top),
                    upward
                )
            }
        }
    #endif

    /// Every release the list, as core reads it now, shows: what Select All
    /// selects. `nil` as `askAboutShownList` says, except that another sort
    /// keeps the answer.
    public func allIds() async -> [String]? {
        await askAboutShownList(droppedBy: \.releasesGeneration) { shown in
            try await library.storageManagerReads.storageIds(
                shown.filter,
                shown.search
            )
        }
    }

    /// Ask core about the list on screen with `read`. `nil` before the first
    /// list shows; when `count` advances before the answer comes, which then
    /// answers for a list the person has left; and when the read fails. A
    /// failure goes to `onError`, unless the caller's task was cancelled or
    /// `count` advanced, and then it is only logged.
    private func askAboutShownList<Answer>(
        droppedBy count: KeyPath<StorageManagerStore, Int> = \.generation,
        _ read: (ShownList) async throws -> Answer?
    ) async -> Answer? {
        guard let shown else { return nil }
        let asked = self[keyPath: count]
        do {
            let answer = try await read(shown)
            guard asked == self[keyPath: count] else {
                storageStoreLogger.debug(
                    "Dropping an answer about a list another one replaced"
                )
                return nil
            }
            return answer
        }
        catch {
            // A read that a newer gesture or another list replaced, or that
            // was dropped, says nothing.
            if Task.isCancelled || asked != self[keyPath: count] {
                storageStoreLogger.failure(
                    "A replaced read about the list failed",
                    error
                )
            }
            else {
                onError(error)
            }
            return nil
        }
    }
}
