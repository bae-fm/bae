/// What a click or a Shift gesture on a list picks.
public enum Pick<ID: Hashable & Sendable>: Equatable, Sendable {
    /// A plain click or drag: the release `pressed`, or else the one release
    /// it selects. One that selects several and presses none picks none.
    case click(pressed: ID?, selected: Set<ID>)
    /// A Command-click: the release pressed, when the pointer pressed one.
    case commandClick(pressed: ID?)
    /// A Shift gesture, and the release it reaches, when it names one.
    case shift(reached: ID?)
}

/// The releases a list's arrow keys and Shift gestures move from, kept with
/// the list's selection.
public struct Picked<ID: Hashable & Sendable>: Equatable, Sendable {
    /// The release picked last, which the arrow keys move from.
    public let cursor: ID
    /// The release picked last without Shift, which a Shift gesture extends
    /// from; nil once a change of view takes it out of the selection.
    public let anchor: ID?

    /// `id` picked without Shift.
    public static func alone(_ id: ID) -> Picked {
        Picked(cursor: id, anchor: id)
    }

    /// What `picked` becomes once a Shift gesture reaches `id`.
    public static func extended(_ picked: Picked?, to id: ID) -> Picked {
        Picked(cursor: id, anchor: picked?.anchor ?? id)
    }

    /// What `picked` becomes once `pick` is made.
    public static func after(
        _ pick: Pick<ID>,
        from picked: Picked?
    ) -> Picked? {
        switch pick {
        case .click(let pressed, let selected):
            let one = selected.count == 1 ? selected.first : nil
            return (pressed ?? one).map(alone)
        case .commandClick(let pressed):
            return pressed.map(alone) ?? picked
        case .shift(let reached):
            return reached.map { extended(picked, to: $0) } ?? picked
        }
    }

    /// These once a change of view takes `removed` out of the selection.
    public func removing(_ removed: some Sequence<ID>) -> Picked {
        Picked(
            cursor: cursor,
            anchor: anchor.flatMap { removed.contains($0) ? nil : $0 }
        )
    }
}

/// What a Shift press of an arrow key changes in a selection.
public struct ShiftArrow<ID: Hashable & Sendable>: Sendable {
    public let picked: Picked<ID>
    /// The releases it adds: the one it reaches, and core's range to it from
    /// the release picked last without Shift.
    public let added: Set<ID>
    /// The release it takes out: the one picked last, when the press goes
    /// back from it toward the release picked last without Shift.
    public let left: ID?

    /// A press reaching `reached`, with `range` what core lists from the
    /// anchor of `picked`, or from `reached` when it has none, to `reached`.
    public init(from picked: Picked<ID>?, to reached: ID, range: [ID]) {
        let added = Set(range).union([reached])
        self.added = added
        self.picked = .extended(picked, to: reached)
        if let picked, picked.anchor != nil, !range.isEmpty,
            !added.contains(picked.cursor)
        {
            left = picked.cursor
        }
        else {
            left = nil
        }
    }
}
