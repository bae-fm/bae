import BaeKit

#if canImport(AppKit)
    import SwiftUI

    /// One line of a bae menu, as the menu's builder collects it.
    public enum MacMenuEntry {
        case item(MacMenuItem)
        case divider
        /// A quiet title over the group of items under it.
        case header(String)
        /// A sentence in body type that wraps, which chooses nothing.
        case note(String)
        case submenu(MacMenuSubmenu)

        /// Whether the highlight can rest on this line.
        var isChoosable: Bool {
            switch self {
            case .item(let item): !item.isDisabled
            case .submenu: true
            case .divider, .header, .note: false
            }
        }

        public var title: String? {
            switch self {
            case .item(let item): item.title
            case .submenu(let submenu): submenu.title
            case .divider, .header, .note: nil
            }
        }

        /// What tells the line from the others as an open menu takes new
        /// lines; `nil` for a line the highlight never rests on.
        var id: AnyHashable? {
            switch self {
            case .item(let item): item.id
            case .submenu(let submenu): submenu.id
            case .divider, .header, .note: nil
            }
        }
    }

    /// What an item draws in place of its title.
    public enum MacMenuImage {
        /// The system spinner, for items still being read.
        case spinner
        /// A view, such as a rating's stars.
        case view(AnyView)
    }

    extension MacMenuEntry {
        /// Whether a face draws the line as it draws `other`, whatever
        /// choosing either does. Two views can't be compared, so a line with
        /// one draws as no other.
        func drawsAs(_ other: MacMenuEntry) -> Bool {
            switch (self, other) {
            case (.item(let item), .item(let other)):
                item.drawsAs(other)
            case (.submenu(let submenu), .submenu(let other)):
                submenu.title == other.title
                    && submenu.accessory == other.accessory
            case (.header(let title), .header(let other)):
                title == other
            case (.note(let words), .note(let other)):
                words == other
            case (.divider, .divider):
                true
            case (.item, _), (.submenu, _), (.header, _), (.note, _),
                (.divider, _):
                false
            }
        }
    }

    extension MacMenuItem {
        fileprivate func drawsAs(_ other: MacMenuItem) -> Bool {
            let sameImage =
                switch (image, other.image) {
                case (nil, nil), (.spinner, .spinner): true
                default: false
                }
            return sameImage && title == other.title && detail == other.detail
                && isChecked == other.isChecked
                && isDisabled == other.isDisabled && isLink == other.isLink
        }
    }

    /// A glyph at the end of a line, which shows what the line's title
    /// doesn't, such as a folder's scan state. A screen reader hears words
    /// for it, and a pointer resting on the line shows its `help`.
    public struct MacMenuAccessory: Equatable {
        public enum Tone {
            case regular, secondary, danger
        }

        /// What the accessory draws: an SF Symbol, or the caller's own mark
        /// of work in progress, such as a ring that follows how far the work
        /// has got.
        enum Glyph: Equatable {
            case symbol(String)
            /// `id` names what the mark shows, which tells it from the marks
            /// of other lines, and `draw` is told whether its line is
            /// highlighted.
            case progress(
                id: AnyHashable,
                draw: @MainActor (_ highlighted: Bool) -> AnyView
            )

            static func == (left: Glyph, right: Glyph) -> Bool {
                switch (left, right) {
                case (.symbol(let left), .symbol(let right)): left == right
                case (.progress(let left, _), .progress(let right, _)):
                    left == right
                case (.symbol, .progress), (.progress, .symbol): false
                }
            }
        }

        let glyph: Glyph
        public let tone: Tone
        public let help: String?
        /// What a screen reader hears as the line's value.
        public let spokenText: String

        /// A symbol, whose `words` are its help and what a screen reader
        /// hears.
        public init(symbol: String, tone: Tone = .regular, words: String) {
            self.init(
                glyph: .symbol(symbol),
                tone: tone,
                help: words,
                spokenText: words
            )
        }

        /// A mark of work in progress, which `draw` makes. A screen reader
        /// hears `activity`, which names the work, and then the `help`.
        public static func progress(
            _ activity: String,
            id: AnyHashable,
            help: String? = nil,
            draw: @escaping @MainActor (_ highlighted: Bool) -> some View
        ) -> MacMenuAccessory {
            MacMenuAccessory(
                glyph: .progress(id: id) { AnyView(draw($0)) },
                tone: .secondary,
                help: help,
                spokenText: [activity, help].compactMap { $0 }
                    .joined(separator: "\n")
            )
        }

        private init(
            glyph: Glyph,
            tone: Tone,
            help: String?,
            spokenText: String
        ) {
            self.glyph = glyph
            self.tone = tone
            self.help = help
            self.spokenText = spokenText
        }
    }

    /// What can stand in a menu's builder: an item, a divider, a section, a
    /// submenu.
    public protocol MacMenuPart {
        var entries: [MacMenuEntry] { get }
    }

    /// The second line of a two-line item, under its title.
    public enum MacMenuDetail: Equatable {
        case text(String)
        /// The system spinner, for a value still being read.
        case spinner
    }

    /// An item that does something when picked. `checked` draws the mark a
    /// pop-up puts on its chosen item and a menu on an option that is on.
    public struct MacMenuItem: MacMenuPart {
        /// What the item says, and what accessibility reads when the item
        /// draws an image in its place.
        public let title: String
        /// What tells the item from the others as an open menu takes new
        /// lines: its title, unless the title changes while the item stays.
        public let id: AnyHashable
        /// What the menu draws in place of the title, such as a rating's
        /// stars; `nil` draws the title.
        public let image: MacMenuImage?
        public let isChecked: Bool
        public let isDisabled: Bool
        /// The line under the title, which makes the item two lines tall;
        /// `nil` for a one-line item.
        public let detail: MacMenuDetail?
        /// Whether the item opens a page, which draws its title as a link's
        /// words, in detail type and the secondary color.
        public private(set) var isLink = false
        public let action: () -> Void

        /// A title that is localized.
        public init(
            _ title: LocalizedStringResource,
            checked: Bool = false,
            disabled: Bool = false,
            action: @escaping () -> Void
        ) {
            self.init(
                verbatim: String(localized: title),
                checked: checked,
                disabled: disabled,
                action: action
            )
        }

        /// A title that is a name or a value, shown as it is.
        public init(
            verbatim title: String,
            id: AnyHashable? = nil,
            checked: Bool = false,
            disabled: Bool = false,
            detail: MacMenuDetail? = nil,
            action: @escaping () -> Void
        ) {
            self.title = title
            self.id = id ?? AnyHashable(title)
            self.image = nil
            self.isChecked = checked
            self.isDisabled = disabled
            self.detail = detail
            self.action = action
        }

        /// An item the menu draws as `image`, with a localized title that
        /// accessibility reads.
        public init(
            _ title: LocalizedStringResource,
            image: some View,
            checked: Bool = false,
            action: @escaping () -> Void
        ) {
            self.title = String(localized: title)
            self.id = AnyHashable(self.title)
            self.image = .view(AnyView(image))
            self.isChecked = checked
            self.isDisabled = false
            self.detail = nil
            self.action = action
        }

        /// A line that opens a page, which `open` does.
        public static func link(
            _ words: String,
            open: @escaping () -> Void
        ) -> MacMenuItem {
            var item = MacMenuItem(verbatim: words, action: open)
            item.isLink = true
            return item
        }

        public var entries: [MacMenuEntry] { [.item(self)] }

        /// The line of a menu whose items are still being read: a spinner,
        /// which chooses nothing.
        static var waiting: MacMenuItem {
            MacMenuItem(
                title: "",
                image: .spinner,
                isDisabled: true
            )
        }

        private init(title: String, image: MacMenuImage, isDisabled: Bool) {
            self.title = title
            self.id = AnyHashable(title)
            self.image = image
            self.isChecked = false
            self.isDisabled = isDisabled
            self.detail = nil
            self.action = {}
        }
    }

    extension MacMenuItem {
        /// The line between groups of items: `MacMenuItem.divider` stands
        /// among the items.
        public static var divider: MacMenuDivider { MacMenuDivider() }
    }

    /// A line between groups of items; `MacMenuItem.divider` makes one.
    public struct MacMenuDivider: MacMenuPart {
        fileprivate init() {}

        public var entries: [MacMenuEntry] { [.divider] }
    }

    /// Items under a quiet title.
    public struct MacMenuSection: MacMenuPart {
        let title: String
        let content: [MacMenuEntry]

        public init(
            _ title: LocalizedStringResource,
            @MacMenuBuilder content: () -> [MacMenuEntry]
        ) {
            self.init(verbatim: String(localized: title), content: content)
        }

        public init(
            verbatim title: String,
            @MacMenuBuilder content: () -> [MacMenuEntry]
        ) {
            self.title = title
            self.content = content()
        }

        public var entries: [MacMenuEntry] { [.header(title)] + content }
    }

    /// A line that opens more items to its side.
    public struct MacMenuSubmenu: MacMenuPart {
        public let title: String
        /// What tells the submenu from the others as an open menu takes new
        /// lines, so that an open one stays open: its title, unless two can
        /// share a title.
        public let id: AnyHashable
        public let accessory: MacMenuAccessory?
        /// Told each time the submenu opens, for a caller that reads its
        /// items then and gives them to the open menu.
        let opened: (@MainActor () -> Void)?
        public let content: [MacMenuEntry]

        public init(
            _ title: LocalizedStringResource,
            @MacMenuBuilder content: () -> [MacMenuEntry]
        ) {
            self.init(
                verbatim: String(localized: title),
                content: content
            )
        }

        public init(
            verbatim title: String,
            id: AnyHashable? = nil,
            accessory: MacMenuAccessory? = nil,
            opened: (@MainActor () -> Void)? = nil,
            @MacMenuBuilder content: () -> [MacMenuEntry]
        ) {
            self.title = title
            self.id = id ?? AnyHashable(title)
            self.accessory = accessory
            self.opened = opened
            self.content = content()
        }

        public var entries: [MacMenuEntry] { [.submenu(self)] }
    }

    @resultBuilder
    public enum MacMenuBuilder {
        public static func buildExpression(_ part: some MacMenuPart)
            -> [MacMenuEntry]
        {
            part.entries
        }

        public static func buildExpression(_ entries: [MacMenuEntry])
            -> [MacMenuEntry]
        {
            entries
        }

        public static func buildBlock(_ parts: [MacMenuEntry]...)
            -> [MacMenuEntry]
        {
            parts.flatMap { $0 }
        }

        public static func buildOptional(_ part: [MacMenuEntry]?)
            -> [MacMenuEntry]
        {
            part ?? []
        }

        public static func buildEither(first part: [MacMenuEntry])
            -> [MacMenuEntry]
        {
            part
        }

        public static func buildEither(second part: [MacMenuEntry])
            -> [MacMenuEntry]
        {
            part
        }

        public static func buildArray(_ parts: [[MacMenuEntry]])
            -> [MacMenuEntry]
        {
            parts.flatMap { $0 }
        }
    }

    /// What can stand in a pop-up's builder: an option, a divider.
    public struct MacPopUpOption<Value: Hashable> {
        public let title: String
        public let value: Value
        public let isDisabled: Bool
        /// What the closed pop-up shows while this option is chosen, when
        /// that is shorter than the option's own words.
        public let closedTitle: String?
        /// What choosing the option does besides setting the selection.
        public let choose: (() -> Void)?
        /// The line under the title in the open menu, when the option is
        /// two lines tall.
        public let detail: MacMenuDetail?

        public init(
            _ title: LocalizedStringResource,
            value: Value,
            disabled: Bool = false,
            closedTitle: String? = nil
        ) {
            self.init(
                verbatim: String(localized: title),
                value: value,
                disabled: disabled,
                closedTitle: closedTitle
            )
        }

        public init(
            verbatim title: String,
            value: Value,
            disabled: Bool = false,
            closedTitle: String? = nil,
            detail: MacMenuDetail? = nil,
            choose: (() -> Void)? = nil
        ) {
            self.choose = choose
            self.title = title
            self.value = value
            self.isDisabled = disabled
            self.closedTitle = closedTitle
            self.detail = detail
        }
    }

    /// One line of a pop-up: an option to choose, a divider, or a quiet line
    /// of words that chooses nothing.
    public enum MacPopUpEntry<Value: Hashable> {
        case option(MacPopUpOption<Value>)
        case divider
        case note(String)
        /// A line that shows the spinner while the options are being read.
        case waiting
        /// An item that does something and is no option, so it never takes
        /// the check.
        case command(MacMenuItem)
    }

    /// The menu a pop-up opens: an item for each option, the one `selection`
    /// names checked once its value is read, and a divider for each divider.
    public struct MacMenu<Value: Hashable> {
        public let entries: [MacMenuEntry]
        /// The line of the checked item, which the menu opens over the
        /// pop-up; `nil` when no option is `selection`.
        public let chosen: Int?

        public init(
            _ options: [MacPopUpEntry<Value>],
            selection: Value,
            select: @escaping (Value) -> Void
        ) {
            var entries: [MacMenuEntry] = []
            var chosen: Int?
            for entry in options {
                switch entry {
                case .divider:
                    entries.append(.divider)
                case .note(let words):
                    entries.append(.note(words))
                case .waiting:
                    entries.append(.item(.waiting))
                case .command(let item):
                    entries.append(.item(item))
                case .option(let option):
                    // An option whose value is still being read isn't the
                    // chosen one yet, as the boards draw it.
                    let isChosen =
                        option.value == selection && option.detail != .spinner
                    if isChosen { chosen = entries.count }
                    entries.append(
                        .item(
                            MacMenuItem(
                                verbatim: option.title,
                                id: option.value,
                                checked: isChosen,
                                disabled: option.isDisabled,
                                detail: option.detail
                            ) {
                                option.choose?()
                                select(option.value)
                            }
                        )
                    )
                }
            }
            self.entries = entries
            self.chosen = chosen
        }
    }

    @resultBuilder
    public enum MacPopUpBuilder<Value: Hashable> {
        public static func buildExpression(_ option: MacPopUpOption<Value>)
            -> [MacPopUpEntry<Value>]
        {
            [.option(option)]
        }

        public static func buildExpression(_ divider: MacMenuDivider)
            -> [MacPopUpEntry<Value>]
        {
            [.divider]
        }

        public static func buildExpression(_ entries: [MacPopUpEntry<Value>])
            -> [MacPopUpEntry<Value>]
        {
            entries
        }

        public static func buildBlock(_ parts: [MacPopUpEntry<Value>]...)
            -> [MacPopUpEntry<Value>]
        {
            parts.flatMap { $0 }
        }

        public static func buildOptional(_ part: [MacPopUpEntry<Value>]?)
            -> [MacPopUpEntry<Value>]
        {
            part ?? []
        }

        public static func buildEither(first part: [MacPopUpEntry<Value>])
            -> [MacPopUpEntry<Value>]
        {
            part
        }

        public static func buildEither(second part: [MacPopUpEntry<Value>])
            -> [MacPopUpEntry<Value>]
        {
            part
        }

        public static func buildArray(_ parts: [[MacPopUpEntry<Value>]])
            -> [MacPopUpEntry<Value>]
        {
            parts.flatMap { $0 }
        }
    }
#endif
