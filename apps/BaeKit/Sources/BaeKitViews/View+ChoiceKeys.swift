#if os(macOS)
    import BaeKit
    import SwiftUI

    extension EnvironmentValues {
        /// What a choice of a group takes the keyboard for: by default only
        /// while the Mac's Keyboard navigation is on, as a button does. A
        /// test, which cannot turn that setting on, passes `.edit`.
        @Entry
        public var choiceFocus: FocusInteractions = .activate
    }

    /// Where the keyboard is in one group of choices. The view that draws the
    /// group declares it and passes it to each choice (`choiceKeys`).
    public struct ChoiceKeyboard<Value: Hashable>: DynamicProperty {
        /// The choice that has the keyboard.
        @FocusState
        fileprivate var focused: Value?
        /// The choice the last arrow moved to, until the keyboard leaves the
        /// group. A choice takes the keyboard only once it is focusable, so
        /// an arrow names it here first.
        @State
        fileprivate var reached: Value?

        public init() {}

        fileprivate var focus: FocusState<Value?>.Binding { $focused }
        fileprivate var reach: Binding<Value?> { $reached }
    }

    extension View {
        /// The keyboard of the choice at `place` among a group's `values`, of
        /// which one is `selected`, with its focus ring, which follows a
        /// rounded shape of `cornerRadius`. The group's choices share
        /// `keyboard`, and the button of a choice is not focusable itself.
        ///
        /// Tab stops at one choice of the group: the selected one, or the
        /// first with none. From there Up and Down move to the choice before
        /// and after it in `values`, and Left and Right to the choice on
        /// their side, wrapping at the ends. An arrow chooses the choice it
        /// moves to, and Space the choice the keyboard is at, with `choose`,
        /// which takes the choice's place in `values`. A group that is `off`
        /// takes no keyboard.
        public func choiceKeys<Value: Hashable>(
            at place: Int,
            of values: [Value],
            selected: Value?,
            keyboard: ChoiceKeyboard<Value>,
            cornerRadius: CGFloat = ThemeRadius.control,
            off: Bool = false,
            choose: @escaping (Int) -> Void
        ) -> some View {
            modifier(
                ChoiceKeys(
                    place: place,
                    values: values,
                    selected: selected,
                    focus: keyboard.focus,
                    reached: keyboard.reach,
                    cornerRadius: cornerRadius,
                    off: off,
                    choose: choose
                )
            )
        }
    }

    private struct ChoiceKeys<Value: Hashable>: ViewModifier {
        let place: Int
        let values: [Value]
        let selected: Value?
        let focus: FocusState<Value?>.Binding
        @Binding
        var reached: Value?
        let cornerRadius: CGFloat
        let off: Bool
        let choose: (Int) -> Void

        @Environment(\.choiceFocus)
        private var interactions
        @Environment(\.layoutDirection)
        private var layoutDirection

        private var value: Value { values[place] }

        /// The choice Tab reaches, or the one the keyboard moves to. A
        /// selection can arrive after an arrow chose it, so the arrows lead.
        private var stop: Value? {
            reached ?? selected ?? values.first
        }

        /// The choice with the keyboard stays focusable until the one it
        /// moves to has it.
        private var focusable: Bool {
            !off && (value == stop || value == focus.wrappedValue)
        }

        func body(content: Content) -> some View {
            content
                .accentFocusRing(
                    focus.wrappedValue == value,
                    cornerRadius: cornerRadius
                )
                .focusable(focusable, interactions: interactions)
                .focusEffectDisabled()
                .focused(focus, equals: value)
                .onKeyPress(
                    keys: [
                        .upArrow, .downArrow, .leftArrow, .rightArrow, .space,
                    ],
                    action: press
                )
                .onChange(of: reached) {
                    if reached == value {
                        focus.wrappedValue = value
                    }
                }
                .onChange(of: focus.wrappedValue) {
                    if focus.wrappedValue == nil {
                        reached = nil
                    }
                }
        }

        private func press(_ press: KeyPress) -> KeyPress.Result {
            guard
                press.modifiers.isDisjoint(
                    with: [.command, .control, .option, .shift]
                )
            else { return .ignored }
            let next = press.key == .space ? place : beside(press.key)
            reached = values[next]
            // Each press chooses, as each click does: the choice asked for
            // last can differ from `selected` until its write lands.
            choose(next)
            return .handled
        }

        /// The place of the choice that the arrow key `arrow` moves to from
        /// this one.
        private func beside(_ arrow: KeyEquivalent) -> Int {
            let towardsEnd: KeyEquivalent =
                layoutDirection == .rightToLeft ? .leftArrow : .rightArrow
            let step = arrow == .downArrow || arrow == towardsEnd ? 1 : -1
            return (place + step + values.count) % values.count
        }
    }
#endif
