import AppKit
import BaeKit
import MacComponents
import os.log

private let albumGridAccessibilityLogger = Logger.bae("AlbumGridAccessibility")

/// A card is a group for VoiceOver, which reads its words, then the controls
/// on its cover from the top: its title, artist line and year in that order,
/// then its Album options button, which opens the card's menu (the grid's ⋯
/// button while the tile shows it, and an element of the tile's own
/// otherwise), then its retry while its cover failed to load. Its own press
/// opens or closes the album. Each frame is where the rows put the card, so
/// while the card moves VoiceOver reads the place it moves to.
extension MacAlbumTile {
    override func isAccessibilityElement() -> Bool { true }

    override func accessibilityRole() -> NSAccessibility.Role? { .group }

    override func accessibilityChildren() -> [Any]? {
        readingOrder()
    }

    /// VoiceOver reads the children in the order the card lists them, not
    /// by where each stands.
    override func accessibilityChildrenInNavigationOrder()
        -> [any NSAccessibilityElementProtocol]?
    {
        readingOrder()
    }

    /// The card's elements in the order VoiceOver reads them.
    private func readingOrder() -> [any NSAccessibilityElementProtocol]? {
        guard let elements else { return nil }
        let retry: [any NSAccessibilityElementProtocol] =
            face == .failed ? [elements.retry] : []
        let words: [any NSAccessibilityElementProtocol] = elements.lines
        // The ⋯ button's hosting view is a container: VoiceOver reads the
        // pop-up button inside it, which stands where the tile stands now.
        if let optionsButton, optionsButton.superview === self {
            let shown = NSAccessibility.navigationElements(
                NSAccessibility.unignoredChildren(from: [optionsButton])
            )
            if !shown.isEmpty { return words + shown + retry }
        }
        return words + [elements.options] + retry
    }

    override func accessibilityFrame() -> NSRect {
        screenFrame(of: CGRect(origin: .zero, size: modelFrame.size))
    }

    override func accessibilityPerformPress() -> Bool {
        actions.tap([])
        return true
    }

    /// Makes the elements of the tile's props.
    func makeElements() {
        var lines: [(String, AlbumCardPart)] = [(props.title, .title)]
        if let artist = props.artist {
            lines.append((artist, .artistLine))
        }
        if let year = props.year {
            lines.append((PressingText.year(year, locale: locale), .year))
        }
        let words = lines.map { words, part in
            AlbumCardElement(
                of: self,
                part: part,
                kind: .line(
                    words: words,
                    // The title says an unplayable album is elsewhere.
                    help: part == .title && props.unplayable
                        ? String(localized: "Not on this device") : nil
                )
            )
        }
        let retry = AlbumCardElement(
            of: self,
            part: .cover,
            kind: .button(
                label: ImagePlaceholderView.retryLabel,
                help: ImagePlaceholderView.retryHelp,
                press: .retry
            )
        )
        let options = AlbumCardElement(
            of: self,
            part: .cover,
            kind: .button(
                label: String(localized: "Album options"),
                help: nil,
                press: .menu
            )
        )
        elements = AlbumCardElements(
            lines: words,
            retry: retry,
            options: options
        )
    }

    /// Runs the press of one of the card's buttons.
    fileprivate func press(_ press: AlbumCardElement.Press) {
        switch press {
        case .retry: retryCover()
        case .menu: openMenu()
        }
    }

    /// Opens the card's menu at its cover's top trailing corner, once the
    /// press that asks for it has returned.
    private func openMenu() {
        let menu = actions.menu().contextMenu()
        let layout = cardLayout
        let corner = layoutDirection.placed(
            CGRect(
                origin: CGPoint(x: layout.cover.maxX, y: layout.cover.minY),
                size: .zero
            ),
            inWidth: layout.width
        )
        Task { @MainActor [weak self] in
            guard let self else { return }
            _ = menu.popUp(positioning: nil, at: corner.origin, in: self)
        }
    }

    /// `part` of the card where the rows put it, on the screen; none for a
    /// line the card does not show.
    fileprivate func screenFrame(of part: AlbumCardPart) -> NSRect {
        let layout = AlbumCardLayout(
            width: modelFrame.width,
            showsArtistLine: props.artist != nil
        )
        let frame: CGRect? =
            switch part {
            case .title: layout.title
            case .artistLine: layout.artistLine
            case .year: layout.year
            case .cover: layout.cover
            }
        guard let frame else { return .zero }
        return screenFrame(of: frame)
    }

    /// The line `part` draws, as the tile last laid it out; none for the
    /// cover, and for a line the tile has not drawn.
    fileprivate func drawnLine(of part: AlbumCardPart) -> AlbumCardLine? {
        switch part {
        case .title: title.line
        case .artistLine: artistLine.line
        case .year: year.line
        case .cover: nil
        }
    }

    /// `frame`, in the card's points where the rows put the card, on the
    /// screen.
    private func screenFrame(of frame: CGRect) -> NSRect {
        guard let superview else { return .zero }
        return NSAccessibility.screenRect(
            fromView: superview,
            rect: frame.offsetBy(dx: modelFrame.minX, dy: modelFrame.minY)
        )
    }
}

extension NSAccessibility {
    /// `children` as the elements of a navigation order, which lists
    /// accessibility elements only. Logs each child that is none, because
    /// VoiceOver does not reach it.
    static func navigationElements(
        _ children: [Any]
    ) -> [any NSAccessibilityElementProtocol] {
        children.compactMap { child in
            guard let element = child as? any NSAccessibilityElementProtocol
            else {
                albumGridAccessibilityLogger.warning(
                    "VoiceOver's order leaves out a \(type(of: child)), which is no accessibility element"
                )
                return nil
            }
            return element
        }
    }
}

/// A card's elements for VoiceOver: its lines of words, the retry of a
/// cover that failed to load, and its Album options button.
struct AlbumCardElements {
    let lines: [AlbumCardElement]
    let retry: AlbumCardElement
    let options: AlbumCardElement
}

/// A part of a card that one of its elements stands for.
enum AlbumCardPart {
    case title
    case artistLine
    case year
    case cover
}

/// One part of a card that VoiceOver reads: a line of its words or one of
/// its buttons. It answers the accessibility API itself, as an element that
/// lists in a navigation order.
final class AlbumCardElement: NSObject, NSAccessibilityElementProtocol {
    /// What a button of the card does when pressed.
    enum Press {
        /// Loads a cover that failed to load again.
        case retry
        /// Opens the card's menu.
        case menu
    }

    /// What the element is: a line of the tile's words, or a button.
    enum Kind {
        /// A line that reads `words`, then `help` when it has one.
        case line(words: String, help: String?)
        /// A button that reads `label` and `help`, and runs `press`.
        case button(label: String, help: String?, press: Press)
    }

    private weak var card: MacAlbumTile?
    private let part: AlbumCardPart
    private let kind: Kind

    init(of card: MacAlbumTile, part: AlbumCardPart, kind: Kind) {
        self.card = card
        self.part = part
        self.kind = kind
        super.init()
    }

    // periphery:ignore - VoiceOver calls it by name.
    @objc
    func isAccessibilityElement() -> Bool { true }

    // periphery:ignore - VoiceOver calls it by name.
    @objc
    func accessibilityRole() -> NSAccessibility.Role? {
        switch kind {
        case .line: .staticText
        case .button: .button
        }
    }

    // periphery:ignore - VoiceOver calls it by name.
    @objc
    func accessibilityValue() -> Any? {
        guard case .line(let words, _) = kind else { return nil }
        return words
    }

    // A line's words, which its value gives, in the font and colour the
    // tile draws the line in; none for a button, and for a line the tile
    // has not drawn. The tile draws new props' words only at its next
    // layout, and no prop sets a line's font or colour. No protocol
    // requirement declares it, so it runs on the main actor, where
    // VoiceOver asks.
    // periphery:ignore - VoiceOver calls it by name.
    @MainActor
    @objc(accessibilityAttributedStringForRange:)
    func accessibilityAttributedString(
        for range: NSRange
    ) -> NSAttributedString? {
        guard case .line(let words, _) = kind,
            let line = card?.drawnLine(of: part)
        else { return nil }
        return .accessibilityWords(
            words,
            font: line.font,
            color: line.color,
            in: range
        )
    }

    // periphery:ignore - VoiceOver calls it by name.
    @objc
    func accessibilityLabel() -> String? {
        guard case .button(let label, _, _) = kind else { return nil }
        return label
    }

    // periphery:ignore - VoiceOver calls it by name.
    @objc
    func accessibilityHelp() -> String? {
        switch kind {
        case .line(_, let help), .button(_, let help, _): help
        }
    }

    func accessibilityParent() -> Any? { card }

    // VoiceOver asks on the main thread.
    func accessibilityFrame() -> NSRect {
        let card = card
        let part = part
        return MainActor.assumeIsolated {
            card?.screenFrame(of: part) ?? .zero
        }
    }

    // periphery:ignore - VoiceOver calls it by name.
    @objc
    func accessibilityPerformPress() -> Bool {
        guard case .button(_, _, let press) = kind else { return false }
        let card = card
        MainActor.assumeIsolated {
            card?.press(press)
        }
        return true
    }
}
