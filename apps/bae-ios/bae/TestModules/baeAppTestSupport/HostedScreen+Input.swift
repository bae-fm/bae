import UIKit
import XCTest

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

    /// Sets the text of the field `query` matches to `text` and sends the
    /// change its editing sends, with no focus: a field that takes the focus
    /// leaves the keyboard's windows over the screens of the tests after it.
    func replaceTextWithoutFocus(in query: HostedQuery, with text: String) async throws {
        let element = try await element(query)
        guard let field = element.object as? UITextField else {
            throw NothingToDrive(description: "\(query) is no text field")
        }
        field.text = text
        field.sendActions(for: .editingChanged)
        NotificationCenter.default.post(name: UITextField.textDidChangeNotification, object: field)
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
        field.becomeFirstResponder()
        return field
    }

    private func focusedField() -> (any UIView & UITextInput)? {
        textInputs().first { $0.isFirstResponder }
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

    /// Pulls the full player's card `down` points, one step of `step` points
    /// at each idle of the main run loop, and lets go (`IosPullToClose`).
    func pullFullPlayer(_ down: CGFloat, step: CGFloat = 4) async throws {
        let card = try fullPlayerCard()
        for at in stride(from: step, through: down, by: step) {
            card.follow(at)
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
    /// adjust does (`IosSliderElement`).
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

    /// Scrolls the scroll view under the middle of the screen `points` down
    /// its content, one step of `step` points at each idle of the main run
    /// loop, as a finger there that drags the content up moves it, and
    /// holds it. Content shorter than the scroll view moves as far, as under
    /// a finger whose drag stretches it.
    func scroll(_ points: CGFloat, step: CGFloat = 8) async throws {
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
        let start = scroll.contentOffset
        for at in stride(from: step, through: points, by: step) {
            scroll.setContentOffset(CGPoint(x: start.x, y: start.y + at), animated: false)
            try await nextFrame()
        }
    }

    /// Moves the list row `query` matches to the place of the row `target`
    /// matches, as a drag of the lifted row and a drop there do: the list's
    /// collection view moves it, and the list's move action runs.
    func moveRow(_ query: HostedQuery, to target: HostedQuery) async throws {
        let row = try await element(query)
        let place = try await element(target)
        guard let list = view(of: UICollectionView.self, at: row.frame) else {
            throw NothingToDrive(description: "\(query) is in no list")
        }
        let from = list.convert(CGPoint(x: row.frame.midX, y: row.frame.midY), from: nil)
        let to = list.convert(CGPoint(x: place.frame.midX, y: place.frame.midY), from: nil)
        guard let lifted = list.indexPathForItem(at: from),
            list.beginInteractiveMovementForItem(at: lifted)
        else {
            throw NothingToDrive(description: "the list does not lift \(query)")
        }
        list.updateInteractiveMovementTargetPosition(to)
        try await nextFrame()
        list.endInteractiveMovement()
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
