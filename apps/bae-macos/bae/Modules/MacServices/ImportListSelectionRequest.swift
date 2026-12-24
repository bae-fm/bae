import AppKit
import BaeKit

/// How a person pointed at rows of the list.
public enum SelectionGesture {
    /// A plain click: select exactly what it names.
    case replace
    /// Command held: add and take out, keeping the rest.
    case toggle
    /// Shift held: select the whole run from the anchor.
    case extend
}

extension SelectionGesture {
    /// The gesture the keys held down make of a change to the list's rows.
    public init(_ modifiers: NSEvent.ModifierFlags) {
        if modifiers.contains(.command) {
            self = .toggle
        }
        else if modifiers.contains(.shift) {
            self = .extend
        }
        else {
            self = .replace
        }
    }
}

/// What the table's own selection handling proposed for a person's click or
/// typed letters, read as the change it makes to the keys the screen keeps selected.
///
/// The table's own selection only proposes rows by position, some of them
/// headers or rows whose page has not loaded, and ImportListSelectionRequest
/// says what that proposal means for the kept keys.
public struct ImportListSelectionRequest {
    /// The rows the table proposes to have selected.
    let proposed: IndexSet
    /// The rows the table highlights now.
    let current: IndexSet
    let gesture: SelectionGesture
    /// The row the pointer pressed, for a click.
    let target: Int?
    /// The releases the keys and gestures move from now. A Shift gesture
    /// extends from their anchor when the run it proposes starts at a row
    /// whose page has gone.
    let picked: Picked<Data>?
    /// The candidate key the row at a position selects: `nil` for a group
    /// header and for a row whose page has not landed.
    let key: (Int) -> Data?

    public init(
        proposed: IndexSet,
        current: IndexSet,
        gesture: SelectionGesture,
        target: Int?,
        picked: Picked<Data>?,
        key: @escaping (Int) -> Data?
    ) {
        self.proposed = proposed
        self.current = current
        self.gesture = gesture
        self.target = target
        self.picked = picked
        self.key = key
    }

    /// The rows a Shift-click spans, by the keys at its two ends: core reads
    /// every row between them, loaded or not.
    public struct Run: Equatable, Sendable {
        let from: Data
        let to: Data
    }

    /// A change to the kept keys. `ImportSelection.edit` makes it to the
    /// keys the selection holds when the change arrives.
    public enum Edit: Equatable {
        /// Select exactly these keys.
        case only(Set<Data>)
        /// Add `add` and take out `remove`, keeping every other key, then
        /// add the rows of `range` once core reads them.
        case adjust(add: Set<Data>, remove: Set<Data>, range: Run?)
    }

    /// What the proposal asks of the kept keys.
    public enum Answer: Equatable {
        /// It lands on nothing that can be selected: a header, a row still
        /// loading.
        case rejected
        /// It changes nothing.
        case unchanged
        /// Make `edit` to the kept keys, and move from `picked` next.
        case change(Edit, picked: Picked<Data>?)
    }

    public var answer: Answer {
        let proposedKeys = Set(proposed.compactMap(key))
        guard proposed.isEmpty || !proposedKeys.isEmpty else {
            return .rejected
        }
        let highlighted = Set(current.compactMap(key))
        switch gesture {
        case .replace:
            // The row the pointer pressed, or else the one row proposed.
            // Several rows proposed with no pressed row pick none.
            let pointed =
                target.flatMap(key)
                ?? (proposedKeys.count == 1 ? proposedKeys.first : nil)
            return .change(
                .only(proposedKeys),
                picked: pointed.map(Picked.alone)
            )
        case .toggle:
            let add = proposedKeys.subtracting(highlighted)
            let remove = highlighted.subtracting(proposedKeys)
            guard !add.isEmpty || !remove.isEmpty else { return .unchanged }
            return .change(
                .adjust(add: add, remove: remove, range: nil),
                picked: target.flatMap(key).map(Picked.alone) ?? picked
            )
        case .extend:
            return extended(proposedKeys, highlighted: highlighted)
        }
    }

    /// A Shift gesture: the rows it proposes join the kept keys at once, and
    /// core gets the two ends of the rows it spans, to read every row between
    /// them, loaded or not. A Shift gesture that only shrinks the rows it
    /// spans takes out the rows it drops.
    private func extended(
        _ proposedKeys: Set<Data>,
        highlighted: Set<Data>
    ) -> Answer {
        let added = proposed.subtracting(current)
        guard let first = added.first, let last = added.last else {
            let remove = highlighted.subtracting(proposedKeys)
            guard !remove.isEmpty else { return .unchanged }
            return .change(
                .adjust(add: [], remove: remove, range: nil),
                picked: target.flatMap(key)
                    .map { .extended(picked, to: $0) } ?? picked
            )
        }
        let end = target ?? (last > (current.last ?? -1) ? last : first)
        guard let to = key(end),
            let run = proposed.rangeView.first(where: { $0.contains(end) })
        else { return .rejected }
        let start =
            end == run.upperBound - 1 ? run.lowerBound : run.upperBound - 1
        // The run's far end is where the selection already stood; its page
        // may have gone while the person scrolled to this end.
        guard
            let from = key(start) ?? picked?.anchor
                ?? firstKey(from: start, to: end)
        else { return .rejected }
        return .change(
            .adjust(
                add: proposedKeys,
                remove: [],
                range: Run(from: from, to: to)
            ),
            picked: .extended(picked, to: to)
        )
    }

    /// The first row from `start` towards `end` that selects a candidate.
    private func firstKey(from start: Int, to end: Int) -> Data? {
        let step = start <= end ? 1 : -1
        return stride(from: start, through: end, by: step)
            .lazy
            .compactMap(key)
            .first
    }
}
