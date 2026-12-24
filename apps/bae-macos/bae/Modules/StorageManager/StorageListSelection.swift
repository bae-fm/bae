import BaeKit
import MacServices

/// The Storage Manager's selection: the ids of the selected releases, and the
/// releases its arrow keys and Shift gestures move from. One method makes
/// each change, so both change together.
struct StorageListSelection: Equatable {
    private(set) var ids: Set<String>
    private(set) var picked: Picked<String>?

    /// `ids` selected, picked alone when they are one release.
    init(_ ids: Set<String> = []) {
        self.ids = ids
        picked = Picked.after(
            .click(pressed: nil, selected: ids),
            from: nil
        )
    }

    /// `id` selected alone.
    mutating func select(_ id: String) {
        self = StorageListSelection([id])
    }

    /// A plain click or drag selects `proposed`, and picks the release
    /// `pressed`, or else the one release proposed.
    mutating func replace(with proposed: Set<String>, pressed: String?) {
        ids = proposed
        picked = Picked.after(
            .click(pressed: pressed, selected: proposed),
            from: picked
        )
    }

    /// A Command-click on `pressed` adds `added` and takes out `removed`.
    mutating func toggle(
        adding added: Set<String>,
        removing removed: Set<String>,
        pressed: String?
    ) {
        ids = ids.union(added).subtracting(removed)
        picked = Picked.after(.commandClick(pressed: pressed), from: picked)
    }

    /// A Shift-click that reaches `reached` adds the rows it proposes.
    mutating func extend(adding proposed: Set<String>, to reached: String) {
        ids.formUnion(proposed)
        picked = Picked.after(.shift(reached: reached), from: picked)
    }

    /// A Shift-click that only shrinks the rows it spans takes out `removed`.
    mutating func shrink(removing removed: Set<String>, pressed: String?) {
        ids.subtract(removed)
        picked = Picked.after(.shift(reached: pressed), from: picked)
    }

    /// Core's rows between the two ends of a Shift-click join the selection.
    mutating func add(_ range: [String]) {
        ids.formUnion(range)
    }

    /// Select All selects `all`, and picks none.
    mutating func selectAll(_ all: [String]) {
        ids = Set(all)
        picked = nil
    }

    /// A Shift press of an arrow key makes the change core says it makes.
    mutating func apply(_ extended: BridgeStorageListExtension) {
        let made = Picked.afterShiftArrow(
            to: extended.release.releaseId,
            adding: extended.range,
            removing: extended.left,
            from: ids,
            picked: picked
        )
        ids = made.ids
        picked = made.picked
    }
}
