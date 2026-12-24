import UIKit

@testable import IosComponents
@testable import ShotsHarness

/// Input a hosted screen takes through the code its gestures and fields
/// call: UIKit has no public way to make a touch.
extension HostedScreen {
    /// What a gesture found no view to drive.
    struct NothingToDrive: Error, CustomStringConvertible {
        let description: String
    }

    // MARK: - Text

    /// Puts the keyboard on the field before the test counts what typing
    /// does, and returns once the keyboard has shown, so the keyboard's
    /// arrival lays out the window before the count starts.
    func focusField(_ query: HostedQuery) async throws {
        guard focusedField() == nil else {
            _ = try await textField(query)
            return
        }
        try await awaitingKeyboard(.shows) { _ = try await textField(query) }
    }

    /// Runs `input`, which makes the keyboard show or hide, and returns once
    /// it has, so the window's layout for the keyboard is over. The app's
    /// settled state doesn't cover the keyboard's animation.
    func awaitingKeyboard(
        _ change: KeyboardChange,
        _ input: () async throws -> Void
    ) async throws {
        let notice = KeyboardNotice(change.notification)
        defer { notice.stop() }
        try await input()
        try await wait(for: "the keyboard to \(change)") { notice.hasArrived }
    }

    /// Types `text` into the field `query` matches, as the keyboard does,
    /// after the text already in it.
    func type(_ text: String, into query: HostedQuery) async throws {
        let field = try await textField(query)
        field.insertText(text)
    }

    /// Types `text` into the field that has the focus, once one has it, as
    /// the keyboard does.
    func type(_ text: String) async throws {
        try await wait(for: "a field to take the focus") { focusedField() != nil }
        guard let field = focusedField() else {
            preconditionFailure("the wait ended once a field had the focus")
        }
        field.insertText(text)
    }

    /// Types `text` into the field `query` matches in place of all the text
    /// in it, as the keyboard does over a selection of it all.
    func replaceText(in query: HostedQuery, with text: String) async throws {
        let field = try await textField(query)
        field.selectedTextRange = field.textRange(
            from: field.beginningOfDocument,
            to: field.endOfDocument
        )
        field.insertText(text)
    }

    /// The text field or text view of the element `query` matches, with
    /// the focus.
    private func textField(_ query: HostedQuery) async throws -> any UIView & UITextInput {
        let element = try await element(query)
        let middle = CGPoint(x: element.frame.midX, y: element.frame.midY)
        let field =
            element.object as? any UIView & UITextInput
            ?? textInputs().last { $0.convert($0.bounds, to: nil).contains(middle) }
        guard let field else {
            throw NothingToDrive(description: "\(query) has no text field")
        }
        guard field.isFirstResponder || field.becomeFirstResponder() else {
            throw NothingToDrive(description: "\(query) did not take keyboard focus")
        }
        return field
    }

    private func focusedField() -> (any UIView & UITextInput)? {
        textInputs().first { $0.isFirstResponder }
    }

    var hasFocusedTextField: Bool {
        focusedField() is UITextField
    }

    /// Every text field and text view in this screen's window.
    private func textInputs() -> [any UIView & UITextInput] {
        views(of: UIView.self).filter { $0 is UITextField || $0 is UITextView }
            .compactMap { $0 as? any UIView & UITextInput }
    }

    // MARK: - Gestures

    /// Opens the menu of the row `query` matches, as a long press on it
    /// that holds does (`IosRowLongPress`).
    func openMenu(ofRow query: HostedQuery) async throws {
        let row = try await element(query)
        guard let press = view(of: IosRowLongPress.RowView.self, at: row.frame) else {
            throw NothingToDrive(description: "\(query) has no long press")
        }
        press.open()
    }

    /// Swipes the pushed screen from its leading edge `moved` points across,
    /// one step of `step` points at each idle of the main run loop, and lets
    /// go (`IosSwipeBack`).
    func swipeBack(_ moved: CGFloat, step: CGFloat = 8) async throws {
        guard let swipe = views(of: IosSwipeBackAnchor.self).last(where: { $0.swipe.isEnabled })
        else {
            throw NothingToDrive(description: "no screen here goes back on a swipe")
        }
        for at in stride(from: step, through: moved, by: step) {
            swipe.follow(at)
            try await nextFrame()
        }
        swipe.release(moved: moved, thrown: moved)
    }

    /// Closes the frontmost sheet as a swipe down on it does: UIKit closes
    /// the sheet without running its Cancel button.
    func swipeSheetAway() async throws {
        guard let sheet = window.presentedControllers.last else {
            throw NothingToDrive(description: "no sheet shows here")
        }
        await withCheckedContinuation { dismissal in
            sheet.dismiss(animated: true) { dismissal.resume() }
        }
    }

    /// Pulls the full player's card `down` points, one step of `step` points
    /// at each idle of the main run loop, and lets go (`IosPullToClose`). The
    /// card's container lays out after each step, as a device's display cycle
    /// may on any frame of a pull.
    func pullFullPlayer(_ down: CGFloat, step: CGFloat = 4) async throws {
        let card = try fullPlayerCard()
        for at in stride(from: step, through: down, by: step) {
            card.follow(at)
            card.view.setNeedsLayout()
            card.view.layoutIfNeeded()
            try await nextFrame()
        }
        card.release(thrown: down)
    }

    /// The full player's card, which closes on a pull down
    /// (`IosPullToClose`).
    private func fullPlayerCard() throws -> IosPullToCloseController {
        guard
            let card = views(of: UIView.self).lazy
                .compactMap({ $0.next as? IosPullToCloseController }).first
        else {
            throw NothingToDrive(description: "no card here closes on a pull")
        }
        return card
    }

    /// Adjusts the slider named `label` one step up or down, as VoiceOver's
    /// adjust does (`IosSliderElementView`).
    func adjust(_ label: String, up: Bool) async throws {
        try await wait(for: "the slider \(label) to show") {
            views(of: IosSliderElementView.self).contains { $0.accessibilityLabel == label }
        }
        guard
            let slider = views(of: IosSliderElementView.self)
                .first(where: { $0.accessibilityLabel == label })
        else {
            throw NothingToDrive(description: "no slider named \(label)")
        }
        if up {
            slider.accessibilityIncrement()
        }
        else {
            slider.accessibilityDecrement()
        }
    }

    /// Shortens the screen's window by 8 points 10 times, 80 points in all,
    /// as a live resize of the window does, laying it out after each step,
    /// and gives the views that ran their body in those steps, each with how
    /// many times it ran.
    func bodiesWhileShortening() -> [String: Int] {
        window.layoutIfNeeded()
        work.startInteraction()
        for _ in 0..<10 {
            var frame = window.frame
            frame.size.height -= 8
            window.frame = frame
            window.layoutIfNeeded()
        }
        return work.allWork.compactMapValues { $0.bodies > 0 ? $0.bodies : nil }
    }

    /// Scrolls the scroll view under the middle of the screen `points` down
    /// its content, one step of `step` points at each idle of the main run
    /// loop, as a finger there that drags the content up moves it, and
    /// holds it. Content shorter than the scroll view moves as far, as under
    /// a finger whose drag stretches it.
    func scroll(_ points: CGFloat, step: CGFloat = 8) async throws {
        let scroll = try scrollViewUnderMiddle()
        let start = scroll.contentOffset
        for at in stride(from: step, through: points, by: step) {
            scroll.setContentOffset(CGPoint(x: start.x, y: start.y + at), animated: false)
            try await nextFrame()
        }
    }

    /// Scrolls the scroll view under the middle of the screen down to the end
    /// of its content, one step of 8 points at each idle of the main run
    /// loop. It reads the content's height before each step, because a lazy
    /// page changes its height as the scroll reaches more of it.
    func scrollToEnd() async throws {
        let step: CGFloat = 8
        let scroll = try scrollViewUnderMiddle()
        func end() -> CGFloat {
            scroll.contentSize.height + scroll.adjustedContentInset.bottom - scroll.bounds.height
        }
        var reached = scroll.contentOffset.y
        while reached < end() {
            let next = min(reached + step, end())
            scroll.setContentOffset(CGPoint(x: scroll.contentOffset.x, y: next), animated: false)
            // UIKit rounds an offset to a whole pixel, so the last step can
            // move nothing.
            guard scroll.contentOffset.y > reached else { return }
            reached = scroll.contentOffset.y
            try await nextFrame()
        }
    }

    /// The scroll view under the middle of the screen that scrolls down.
    private func scrollViewUnderMiddle() throws -> UIScrollView {
        window.layoutIfNeeded()
        let middle = CGPoint(x: window.bounds.midX, y: window.bounds.midY)
        var touched = window.hitTest(middle, with: nil)
        while let view = touched,
            !(view is UIScrollView
                && (view.bounds.height > view.bounds.width
                    || (view as? UIScrollView)?.alwaysBounceVertical == true))
        {
            touched = view.superview
        }
        guard let scroll = touched as? UIScrollView else {
            throw NothingToDrive(description: "nothing under the middle of the screen scrolls down")
        }
        return scroll
    }

    /// UIKit exposes no touch for a long press. Ask the list whether the row
    /// moves and send the layout's destination to its drop handler. This
    /// exercises SwiftUI's move handling without simulating a finger.
    func moveRow(_ row: HostedElement, to destination: HostedElement) throws {
        guard let list = view(of: UICollectionView.self, at: row.frame) else {
            throw NothingToDrive(description: "No list shows \(row.label).")
        }
        func centre(_ item: HostedElement) -> CGPoint {
            list.convert(CGPoint(x: item.frame.midX, y: item.frame.midY), from: nil)
        }
        let target = centre(destination)
        guard let start = list.indexPathForItem(at: centre(row)),
            let end = list.indexPathForItem(at: target), start != end
        else {
            throw NothingToDrive(description: "The list needs two visible rows for this move.")
        }
        guard list.dragInteractionEnabled, list.dragDelegate != nil, list.dropDelegate != nil,
            let source = list.dataSource,
            source.collectionView?(list, canMoveItemAt: start) == true
        else {
            throw NothingToDrive(description: "The list refused to lift \(row.label).")
        }
        let drop = list.collectionViewLayout.targetIndexPath(
            forInteractivelyMovingItem: start,
            withPosition: target
        )
        guard drop == end, start.section == drop.section,
            let press = view(of: IosRowLongPress.RowView.self, at: row.frame),
            let move = press.move
        else {
            throw NothingToDrive(
                description: "The list cannot move this row to \(destination.label)."
            )
        }
        // A playlist's scrolling header occupies a cell before its tracks.
        // SwiftUI numbers the tracks from zero and inserts before an index.
        let section = list.indexPathsForVisibleItems.filter { $0.section == start.section }.sorted()
        guard section.first?.item == 0,
            let first = section.first(where: {
                $0 == start || source.collectionView?(list, canMoveItemAt: $0) == true
            })
        else {
            throw NothingToDrive(
                description: "The move needs the start of the track list on screen."
            )
        }
        let from = start.item - first.item
        let to = drop.item - first.item
        guard from >= 0, to >= 0 else {
            throw NothingToDrive(description: "A move needs two track rows.")
        }
        move(IndexSet(integer: from), to > from ? to + 1 : to)
    }

    /// Returns at the next idle of the main run loop, once it has run
    /// SwiftUI's and Core Animation's updates of what the step before
    /// changed.
    private func nextFrame(file: StaticString = #filePath, line: UInt = #line) async throws {
        try await Wait.nextIdle(
            before: ContinuousClock.now.advanced(by: HangGuard.duration),
            file: file,
            line: line
        )
    }

    // MARK: - Views

    /// Every view of type `type` in this screen's windows.
    func views<Found: UIView>(of type: Found.Type) -> [Found] {
        window.layoutIfNeeded()
        var found: [Found] = []
        var pending: [UIView] = [window]
        while let view = pending.popLast() {
            guard !view.isHidden else { continue }
            if let match = view as? Found { found.append(match) }
            pending.append(contentsOf: view.subviews.reversed())
        }
        return found
    }

    /// The innermost view of type `type` whose frame on the screen holds the
    /// middle of `frame`.
    private func view<Found: UIView>(of type: Found.Type, at frame: CGRect) -> Found? {
        let middle = CGPoint(x: frame.midX, y: frame.midY)
        return views(of: type).last { $0.convert($0.bounds, to: nil).contains(middle) }
    }
}

/// A change of the keyboard that a test waits for.
enum KeyboardChange {
    case shows
    case hides

    @MainActor
    var notification: Notification.Name {
        switch self {
        case .shows: UIResponder.keyboardDidShowNotification
        case .hides: UIResponder.keyboardDidHideNotification
        }
    }
}

/// Whether the keyboard's notification has arrived since this was made, so
/// one that comes before the test reads it still counts.
@MainActor
private final class KeyboardNotice {
    private(set) var hasArrived = false
    private var observer: (any NSObjectProtocol)?

    init(_ name: Notification.Name) {
        observer = NotificationCenter.default.addObserver(
            forName: name,
            object: nil,
            queue: .main
        ) { [weak self] _ in
            MainActor.assumeIsolated { self?.hasArrived = true }
        }
    }

    func stop() {
        if let observer { NotificationCenter.default.removeObserver(observer) }
        observer = nil
    }
}
