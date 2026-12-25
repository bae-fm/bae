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
        try longPress(of: await element(query)).open()
    }

    /// The view that `row`'s long press is made for.
    func rowView(of row: HostedElement) throws -> UIView {
        try longPress(of: row)
    }

    private func longPress(of row: HostedElement) throws -> IosRowLongPress.RowView {
        guard let press = view(of: IosRowLongPress.RowView.self, at: row.frame) else {
            throw NothingToDrive(description: "\(row.label) has no long press")
        }
        return press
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

    /// Lifts `row` and drops it on `destination` at once.
    func moveRow(_ row: HostedElement, to destination: HostedElement) throws {
        try dropRow(liftRow(row), on: destination)
    }

    /// A row that a drag lifted from its list.
    struct LiftedRow {
        let list: UICollectionView
        let start: IndexPath
        /// The row's place among the list's track rows as the drag lifted it.
        let from: Int
    }

    /// UIKit exposes no touch for a long press. Ask the list's drag delegate
    /// for the row's drag items, as UIKit does when it lifts a row, which runs
    /// the row's `itemProvider` where it has one.
    func liftRow(_ row: HostedElement) throws -> LiftedRow {
        guard let list = view(of: UICollectionView.self, at: row.frame) else {
            throw NothingToDrive(description: "No list shows \(row.label).")
        }
        guard let start = list.indexPathForItem(at: centre(of: row, in: list)),
            list.dragInteractionEnabled, let drag = list.dragDelegate, list.dropDelegate != nil,
            list.dataSource?.collectionView?(list, canMoveItemAt: start) == true
        else {
            throw NothingToDrive(description: "The list refused to lift \(row.label).")
        }
        _ = drag.collectionView(list, itemsForBeginning: DragSession(), at: start)
        let from = try trackPlace(of: start, lifted: start, in: list)
        return LiftedRow(list: list, start: start, from: from)
    }

    /// Sends the list's move handler the slot that `lifted` had as the drag
    /// lifted it, and the layout's destination at `destination`. This
    /// exercises SwiftUI's move handling without simulating a finger.
    func dropRow(_ lifted: LiftedRow, on destination: HostedElement) throws {
        let list = lifted.list
        let target = centre(of: destination, in: list)
        guard let end = list.indexPathForItem(at: target), lifted.start != end else {
            throw NothingToDrive(description: "The list needs two visible rows for this move.")
        }
        let drop = list.collectionViewLayout.targetIndexPath(
            forInteractivelyMovingItem: lifted.start,
            withPosition: target
        )
        guard drop == end, lifted.start.section == drop.section,
            let move = try longPress(of: destination).move
        else {
            throw NothingToDrive(
                description: "The list cannot move a row to \(destination.label)."
            )
        }
        let to = try trackPlace(of: drop, lifted: lifted.start, in: list)
        guard lifted.from >= 0, to >= 0 else {
            throw NothingToDrive(description: "A move needs two track rows.")
        }
        move(IndexSet(integer: lifted.from), to > lifted.from ? to + 1 : to)
    }

    private func centre(of item: HostedElement, in list: UICollectionView) -> CGPoint {
        list.convert(CGPoint(x: item.frame.midX, y: item.frame.midY), from: nil)
    }

    /// The place of `item` among the track rows of the section that `lifted`
    /// is in. A playlist's scrolling header occupies a cell before its tracks.
    /// SwiftUI numbers the tracks from zero and inserts before an index.
    private func trackPlace(
        of item: IndexPath,
        lifted: IndexPath,
        in list: UICollectionView
    ) throws -> Int {
        let section = list.indexPathsForVisibleItems.filter { $0.section == lifted.section }
            .sorted()
        guard section.first?.item == 0,
            let first = section.first(where: {
                $0 == lifted || list.dataSource?.collectionView?(list, canMoveItemAt: $0) == true
            })
        else {
            throw NothingToDrive(
                description: "The move needs the start of the track list on screen."
            )
        }
        return item.item - first.item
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

/// The drag session a lift hands the list's drag delegate.
private final class DragSession: NSObject, UIDragSession {
    var localContext: Any?
    var items: [UIDragItem] { [] }
    var allowsMoveOperation: Bool { true }
    var isRestrictedToDraggingApplication: Bool { true }

    func location(in view: UIView) -> CGPoint { .zero }

    func hasItemsConforming(toTypeIdentifiers typeIdentifiers: [String]) -> Bool { false }

    func canLoadObjects(ofClass aClass: any NSItemProviderReading.Type) -> Bool { false }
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
