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

    /// The selection and picks that `ids` and `picked` become once a Shift
    /// press of an arrow key makes the change core says it makes: `range`
    /// joins the selection, `left` leaves it, and the press reaches `id`.
    public static func afterShiftArrow(
        to id: ID,
        adding range: [ID],
        removing left: ID?,
        from ids: Set<ID>,
        picked: Picked?
    ) -> (ids: Set<ID>, picked: Picked) {
        var made = ids.union(range)
        if let left {
            made.remove(left)
        }
        return (made, extended(picked, to: id))
    }

    /// These once a change of view takes `removed` out of the selection.
    public func removing(_ removed: some Sequence<ID>) -> Picked {
        Picked(
            cursor: cursor,
            anchor: anchor.flatMap { removed.contains($0) ? nil : $0 }
        )
    }
}
