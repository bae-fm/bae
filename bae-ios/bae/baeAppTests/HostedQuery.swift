import UIKit

/// Which elements of a hosted screen a test means: their kind, as VoiceOver
/// tells it from an element's traits, and what their label reads.
struct HostedQuery: CustomStringConvertible {
    enum Kind: String {
        /// What VoiceOver reads as a button: a button, a row that opens
        /// something, a menu and its items.
        case button
        /// Text, which nothing activates.
        case text
        case image
        /// A text field.
        case field
        /// A switch, whose value reads 1 while it is on.
        case toggle
        /// Any element.
        case any
    }

    enum Label {
        case exactly(String)
        case starting(String)
        case containing(String)
        case ending(String)

        func matches(_ label: String) -> Bool {
            switch self {
            case .exactly(let words): label == words
            case .starting(let words): label.hasPrefix(words)
            case .containing(let words): label.contains(words)
            case .ending(let words): label.hasSuffix(words)
            }
        }
    }

    let kind: Kind
    let label: Label

    var description: String {
        switch label {
        case .exactly(let words): "\(kind) “\(words)”"
        case .starting(let words): "\(kind) starting “\(words)”"
        case .containing(let words): "\(kind) containing “\(words)”"
        case .ending(let words): "\(kind) ending “\(words)”"
        }
    }

    @MainActor
    func matches(_ element: HostedElement) -> Bool {
        kind.matches(element) && label.matches(element.label)
    }

    static func button(_ words: String) -> HostedQuery {
        HostedQuery(kind: .button, label: .exactly(words))
    }

    static func button(starting words: String) -> HostedQuery {
        HostedQuery(kind: .button, label: .starting(words))
    }

    static func button(containing words: String) -> HostedQuery {
        HostedQuery(kind: .button, label: .containing(words))
    }

    static func button(ending words: String) -> HostedQuery {
        HostedQuery(kind: .button, label: .ending(words))
    }

    static func text(_ words: String) -> HostedQuery {
        HostedQuery(kind: .text, label: .exactly(words))
    }

    static func image(_ words: String) -> HostedQuery {
        HostedQuery(kind: .image, label: .exactly(words))
    }

    static func field(_ words: String) -> HostedQuery {
        HostedQuery(kind: .field, label: .exactly(words))
    }

    static func toggle(_ words: String) -> HostedQuery {
        HostedQuery(kind: .toggle, label: .exactly(words))
    }

    static func any(_ words: String) -> HostedQuery {
        HostedQuery(kind: .any, label: .exactly(words))
    }

    static func any(starting words: String) -> HostedQuery {
        HostedQuery(kind: .any, label: .starting(words))
    }

    static func any(containing words: String) -> HostedQuery {
        HostedQuery(kind: .any, label: .containing(words))
    }
}

extension HostedQuery.Kind {
    @MainActor
    func matches(_ element: HostedElement) -> Bool {
        let traits = element.traits
        switch self {
        case .button:
            return traits.contains(.button)
        case .text:
            return traits.contains(.staticText) && !traits.contains(.button)
        case .image:
            return traits.contains(.image)
        case .field:
            return element.object is UITextField || element.object is UITextView
                || traits.contains(.searchField)
        case .toggle:
            return traits.contains(.toggleButton)
        case .any:
            return true
        }
    }
}
