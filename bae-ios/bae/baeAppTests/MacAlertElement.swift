import UIKit

/// A text or a button of an alert that AppKit shows as a sheet, as UIKit
/// shows a confirmation dialog for the iPhone app on a Mac (`MacAppKit`):
/// VoiceOver reads the text as text and the button by its title, and
/// activating the button clicks it.
@MainActor
final class MacAlertElement: NSObject {
    /// The alert's NSButton or NSTextField.
    private let view: NSObject
    private let kind: Kind

    private enum Kind {
        case button
        case text
    }

    private init(_ view: NSObject, _ kind: Kind) {
        self.view = view
        self.kind = kind
        super.init()
        isAccessibilityElement = true
        switch kind {
        case .button:
            accessibilityLabel = MacAppKit.value("title", of: view) as String
            accessibilityTraits = .button
        case .text:
            accessibilityLabel = MacAppKit.value("stringValue", of: view) as String
            accessibilityTraits = .staticText
        }
    }

    /// The texts and buttons of every alert AppKit shows now, in the order
    /// of their views.
    static func shown() -> [MacAlertElement] {
        let windows: [NSObject] = MacAppKit.value("windows", of: MacAppKit.application)
        return
            windows
            .filter { window in
                MacAppKit.value("isSheet", of: window) && MacAppKit.value("isVisible", of: window)
            }
            .map { window in MacAppKit.value("contentView", of: window) as NSObject }
            .flatMap(shownViews(below:))
            .compactMap { view in
                if MacAppKit.object(view, isA: "NSButton") { return MacAlertElement(view, .button) }
                if MacAppKit.object(view, isA: "NSTextField") {
                    return MacAlertElement(view, .text)
                }
                return nil
            }
            .filter { $0.accessibilityLabel?.isEmpty == false }
    }

    /// The views below `view` that show, in the order of their views.
    private static func shownViews(below view: NSObject) -> [NSObject] {
        let subviews: [NSObject] = MacAppKit.value("subviews", of: view)
        return
            subviews
            .filter { subview in !MacAppKit.value("isHidden", of: subview) }
            .flatMap { [$0] + shownViews(below: $0) }
    }

    override func accessibilityActivate() -> Bool {
        guard kind == .button else { return false }
        _ = view.perform(NSSelectorFromString("performClick:"), with: nil)
        return true
    }
}
