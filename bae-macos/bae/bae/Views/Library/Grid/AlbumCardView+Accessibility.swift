import AppKit

/// A card is a group for VoiceOver, which reads its title, artist line and
/// year in that order, then its retry while its cover failed to load, and
/// its Album options button, which opens the card's menu. Its own press
/// opens or closes the album. Each frame is where the rows put the card, so
/// while the card moves VoiceOver reads the place it moves to.
extension AlbumCardView {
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
    private func readingOrder() -> [AlbumCardElement]? {
        guard let elements else { return nil }
        let retry = face == .failed ? [elements.retry] : []
        return elements.lines + retry + [elements.options]
    }

    override func accessibilityFrame() -> NSRect {
        screenFrame(of: CGRect(origin: .zero, size: modelFrame.size))
    }

    override func accessibilityPerformPress() -> Bool {
        guard let actions else { return false }
        actions.tap([])
        return true
    }

    /// Makes the elements of the card's content.
    func makeElements() {
        guard let content else {
            elements = nil
            return
        }
        var lines: [(String, AlbumCardPart)] = [(content.album.title, .title)]
        if let artistLine = content.artistLine {
            lines.append((artistLine, .artistLine))
        }
        if let year = content.album.year {
            lines.append((String(year), .year))
        }
        let words = lines.map { words, part in
            AlbumCardElement(
                of: self,
                part: part,
                role: .staticText,
                value: words,
                // The title says an unplayable album is elsewhere.
                help: part == .title && content.isUnplayable
                    ? String(localized: "Not on this device") : nil
            )
        }
        let retry = AlbumCardElement(
            of: self,
            part: .cover,
            role: .button,
            label: ImagePlaceholderView.retryLabel,
            help: ImagePlaceholderView.retryHelp,
            press: .retry
        )
        let options = AlbumCardElement(
            of: self,
            part: .cover,
            role: .button,
            label: String(localized: "Album options"),
            press: .menu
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
        guard let actions else { return }
        let menu = actions.menu().contextMenu()
        let cover = cardLayout.cover
        Task { @MainActor [weak self] in
            guard let self else { return }
            _ = menu.popUp(
                positioning: nil,
                at: CGPoint(x: cover.maxX, y: cover.minY),
                in: self
            )
        }
    }

    /// `part` of the card where the rows put it, on the screen; none for a
    /// line the card does not show.
    fileprivate func screenFrame(of part: AlbumCardPart) -> NSRect {
        let layout = AlbumCardLayout(
            width: modelFrame.width,
            showsArtistLine: content?.artistLine != nil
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

    private weak var card: AlbumCardView?
    private let part: AlbumCardPart
    private let role: NSAccessibility.Role
    private let value: String?
    private let label: String?
    private let help: String?
    private let action: Press?

    init(
        of card: AlbumCardView,
        part: AlbumCardPart,
        role: NSAccessibility.Role,
        value: String? = nil,
        label: String? = nil,
        help: String? = nil,
        press: Press? = nil
    ) {
        self.card = card
        self.part = part
        self.role = role
        self.value = value
        self.label = label
        self.help = help
        action = press
        super.init()
    }

    @objc
    func isAccessibilityElement() -> Bool { true }

    @objc
    func accessibilityRole() -> NSAccessibility.Role? { role }

    @objc
    func accessibilityValue() -> Any? { value }

    @objc
    func accessibilityLabel() -> String? { label }

    @objc
    func accessibilityHelp() -> String? { help }

    func accessibilityParent() -> Any? { card }

    // VoiceOver asks on the main thread.
    func accessibilityFrame() -> NSRect {
        let card = card
        let part = part
        return MainActor.assumeIsolated {
            card?.screenFrame(of: part) ?? .zero
        }
    }

    @objc
    func accessibilityPerformPress() -> Bool {
        guard let action else { return false }
        let card = card
        MainActor.assumeIsolated {
            card?.press(action)
        }
        return true
    }
}
