import BaeKit

#if canImport(AppKit)
    import SwiftUI

    /// Sizes of a bae menu: a face rounded as a card with 6 points of
    /// padding, items 22 points tall as a native menu's rows are, a divider
    /// 11 points tall.
    enum MacMenuMetrics {
        static let padding: CGFloat = 6
        static let cornerRadius: CGFloat = ThemeRadius.card
        static let itemCornerRadius: CGFloat = 6
        static let itemHeight: CGFloat = 22
        /// An item drawn as an image is its 11-point image and the board's
        /// 3 points of padding above and below it.
        static let imageItemHeight: CGFloat = 17
        /// The widest a detail line is, as the board's source menu is.
        static let detailWidth: CGFloat = 360
        static let headerHeight: CGFloat = 22
        static let dividerHeight: CGFloat = 11
        static let markWidth: CGFloat = 11
        /// The board's shadow, 0 8px 24px.
        static let shadowBlur: CGFloat = 24
        static let shadowOffset: CGFloat = 8
        /// Room around the face, for its shadow.
        static let shadowRoom = ShadowedFace.shadowRoom(
            blur: shadowBlur,
            offset: shadowOffset
        )
        /// From the face's left edge to its items' words.
        static let wordsInset: CGFloat =
            padding + ThemeSpace.related + markWidth + ThemeSpace.compact

        /// The height of `words` in `text`'s type wrapped to `width`, each
        /// line as tall as the role `line` names.
        private static func wrapped(
            _ words: String,
            in text: ThemeText = .body,
            line: ThemeText = .body,
            width: CGFloat
        ) -> CGFloat {
            var attributes: [NSAttributedString.Key: Any] = [
                .font: text.nsFont
            ]
            if let line = line.macOSLine {
                let style = NSMutableParagraphStyle()
                style.minimumLineHeight = line
                style.maximumLineHeight = line
                attributes[.paragraphStyle] = style
            }
            let box = (words as NSString)
                .boundingRect(
                    with: CGSize(
                        width: width,
                        height: .greatestFiniteMagnitude
                    ),
                    options: .usesLineFragmentOrigin,
                    attributes: attributes
                )
            return ceil(box.height)
        }

        /// A note is its sentence in body type wrapped to the detail width,
        /// with the board's padding: related above and below, field inset at
        /// each side.
        static func noteHeight(_ words: String) -> CGFloat {
            wrapped(words, width: noteTextWidth) + 2 * ThemeSpace.related
        }

        /// The widest a note's sentence is: the face is at most `detailWidth`
        /// wide, with its padding and the note's field inset around it.
        static let noteTextWidth: CGFloat =
            detailWidth - 2 * padding - 2 * ThemeSpace.fieldInset

        /// The widest a detail line's words are, for a face at most
        /// `detailWidth` wide.
        static let detailTextWidth: CGFloat =
            detailWidth - 3 * ThemeSpace.related - 2 * padding - markWidth

        /// The most lines a detail's words wrap to.
        static let detailLines = 4

        /// An item with a detail is its title's line and the detail under
        /// it, both in detail type as the board's source menu sets them: a
        /// value wrapped to the detail width at the body's line height, up
        /// to four lines, or the spinner with an inline space above and
        /// below it.
        static func detailHeight(_ detail: MacMenuDetail) -> CGFloat {
            let title = wrapped(
                "Ag",
                in: .detail,
                line: .detail,
                width: detailTextWidth
            )
            let under =
                switch detail {
                case .spinner: MacSpinner.systemSize + 2 * ThemeSpace.inline
                case .text(let words):
                    min(
                        wrapped(words, in: .detail, width: detailTextWidth),
                        wrapped("Ag", in: .detail, width: detailTextWidth)
                            * CGFloat(detailLines)
                    )
                }
            return 2 * ThemeSpace.compact + title + ThemeSpace.line + under
        }

        /// The room above line `index`: a line's space between two items
        /// with details, as the board's source menu keeps between its
        /// sources, and none elsewhere.
        static func gap(above index: Int, in entries: [MacMenuEntry])
            -> CGFloat
        {
            guard index > 0,
                case .item(let item) = entries[index], item.detail != nil,
                case .item(let above) = entries[index - 1],
                above.detail != nil
            else { return 0 }
            return ThemeSpace.line
        }

        static func height(of entry: MacMenuEntry) -> CGFloat {
            switch entry {
            case .item(let item):
                item.image != nil
                    ? imageItemHeight
                    : item.detail.map(detailHeight) ?? itemHeight
            case .submenu: itemHeight
            case .header: headerHeight
            case .note(let words): noteHeight(words)
            case .divider: dividerHeight
            }
        }

        /// Each line's frame in the face, measured from its top left.
        static func frames(of entries: [MacMenuEntry], width: CGFloat)
            -> [CGRect]
        {
            var top = padding
            return entries.indices.map { index in
                let entry = entries[index]
                top += gap(above: index, in: entries)
                let frame = CGRect(
                    x: padding,
                    y: top,
                    width: width - 2 * padding,
                    height: height(of: entry)
                )
                top += frame.height
                return frame
            }
        }

        static func faceHeight(of entries: [MacMenuEntry]) -> CGFloat {
            2 * padding
                + entries.indices.reduce(0) {
                    $0 + gap(above: $1, in: entries) + height(of: entries[$1])
                }
        }

        /// The room a face keeps from the edges of the screen's visible
        /// frame.
        static let screenMargin: CGFloat = 4

        /// The tallest a face is on a screen whose visible frame is
        /// `visibleHeight` tall.
        static func tallestFace(onScreenOf visibleHeight: CGFloat) -> CGFloat {
            visibleHeight - 2 * screenMargin
        }

        /// The face's height: all its lines, or `tallest` when they don't
        /// fit, and the face then scrolls.
        static func faceHeight(of entries: [MacMenuEntry], tallest: CGFloat)
            -> CGFloat
        {
            scrollingHeight(of: entries, tallest: tallest)
                ?? faceHeight(of: entries)
        }

        /// The height of a face that scrolls its lines because they pass
        /// `tallest`; nil when they all fit.
        static func scrollingHeight(
            of entries: [MacMenuEntry],
            tallest: CGFloat
        ) -> CGFloat? {
            faceHeight(of: entries) > tallest ? tallest : nil
        }

        /// How far the lines can scroll in a face `faceHeight` tall: the
        /// lines' height beyond what the face shows between its padding.
        static func scrollRange(of entries: [MacMenuEntry], faceHeight: CGFloat)
            -> CGFloat
        {
            max(0, self.faceHeight(of: entries) - faceHeight)
        }

        /// `offset` kept inside the face's scroll range.
        static func clampedScroll(
            _ offset: CGFloat,
            of entries: [MacMenuEntry],
            faceHeight: CGFloat
        ) -> CGFloat {
            min(
                max(0, offset),
                scrollRange(of: entries, faceHeight: faceHeight)
            )
        }

        /// The scroll offset that shows line `row` whole, moving from
        /// `offset` no further than it must.
        static func scroll(
            toShow row: Int,
            of entries: [MacMenuEntry],
            faceHeight: CGFloat,
            from offset: CGFloat
        ) -> CGFloat {
            let line = frames(of: entries, width: 0)[row]
            // The lines show between the face's top and bottom padding.
            let shown = faceHeight - 2 * padding
            var target = offset
            if line.minY - padding < target {
                target = line.minY - padding
            }
            else if line.maxY - padding > target + shown {
                target = line.maxY - padding - shown
            }
            return clampedScroll(target, of: entries, faceHeight: faceHeight)
        }
    }

    /// What one open menu shows and which line the highlight is on.
    @MainActor
    @Observable
    final class MacMenuLevel {
        /// The newest lines, with what choosing each one does.
        @ObservationIgnored
        private(set) var entries: [MacMenuEntry]
        /// The lines the face draws. They look as `entries` do, and what
        /// choosing them does may be older.
        private(set) var drawn: [MacMenuEntry]
        var highlighted: Int?
        /// The level had a highlight, or a key or VoiceOver moved into it,
        /// and no line of it can be chosen, so the first line that can be
        /// takes the highlight when it arrives.
        @ObservationIgnored
        var awaitsFirst = false
        /// The face's height when the lines don't fit the screen and the
        /// face scrolls them; nil when it shows them all.
        var scrollingHeight: CGFloat?
        /// How far the lines have scrolled up, in points.
        var scrollOffset: CGFloat = 0

        init(entries: [MacMenuEntry], highlighted: Int? = nil) {
            self.entries = entries
            drawn = entries
            self.highlighted = highlighted
        }

        /// Takes `entries` in place of the lines, which the face draws again
        /// when they look different.
        func take(_ entries: [MacMenuEntry]) {
            self.entries = entries
            if !entries.elementsEqual(drawn, by: { $0.drawsAs($1) }) {
                drawn = entries
            }
        }
    }

    /// What a menu's face is for, which sets how it draws.
    public enum MacMenuKind: Sendable {
        /// A menu of commands.
        case menu
        /// The options of a pop-up, whose lines end an edge space from the
        /// face.
        case popUp
        /// The sources a field's value can come from, as the board's source
        /// menu draws them: a face with a field's corners and no edge.
        case sources
    }

    /// A menu's face: bae's raised colour with a hairline edge, the
    /// highlighted line in the accent the person chose.
    struct MacMenuFace: View {
        @CountsBody(MacMenuFace.self)
        private var countsBody

        let level: MacMenuLevel
        let kind: MacMenuKind
        /// Whether VoiceOver reads the face's lines: a menu's panel gives
        /// VoiceOver an element of its own for each line instead.
        let readsLines: Bool
        let hover: (Int, Bool) -> Void
        let pick: (Int) -> Void

        @Environment(\.accentChoice)
        private var accent

        var body: some View {
            Group {
                // Hidden only in a panel: an explicit `accessibilityHidden(false)`
                // would show the marks each line hides too.
                if readsLines {
                    face.accessibilityElement(children: .contain)
                }
                else {
                    face.accessibilityHidden(true)
                }
            }
            .countsLayout(countsBody)
        }

        private var lines: some View {
            VStack(alignment: .leading, spacing: 0) {
                ForEach(level.drawn.indices, id: \.self) { index in
                    line(index)
                        .padding(
                            .top,
                            MacMenuMetrics.gap(above: index, in: level.drawn)
                        )
                }
            }
        }

        @ViewBuilder
        private var scrolledLines: some View {
            if let height = level.scrollingHeight {
                lines
                    .offset(y: -level.scrollOffset)
                    .frame(
                        height: height - 2 * MacMenuMetrics.padding,
                        alignment: .top
                    )
                    .clipped()
            }
            else {
                lines
            }
        }

        private var face: some View {
            // The board's source menu draws its face with a field's corners
            // and no edge.
            let listsSources = kind == .sources
            let corner =
                listsSources ? ThemeRadius.field : MacMenuMetrics.cornerRadius
            return
                scrolledLines
                .padding(MacMenuMetrics.padding)
                .fixedSize()
                // The shadow belongs to the face's shape alone: on the whole
                // face it would blur the highlighted line's shadow into the
                // lines around it.
                .background(
                    ShadowedFace(
                        cornerRadius: corner,
                        blur: MacMenuMetrics.shadowBlur,
                        offset: MacMenuMetrics.shadowOffset
                    )
                )
                .overlay(
                    RoundedRectangle(cornerRadius: corner)
                        .strokeBorder(
                            listsSources ? Color.clear : Theme.hairlineStrong,
                            lineWidth: 1
                        )
                )
        }

        private func accessoryColor(
            _ accessory: MacMenuAccessory,
            _ highlighted: Bool
        ) -> Color {
            if highlighted { return Theme.onFill }
            switch accessory.tone {
            case .regular: return Theme.textPrimary
            case .secondary: return Theme.textSecondary
            case .danger: return Theme.danger
            }
        }

        @ViewBuilder
        private func accessoryGlyph(
            _ accessory: MacMenuAccessory,
            _ highlighted: Bool
        ) -> some View {
            switch accessory.glyph {
            case .symbol(let name):
                Image(systemName: name)
                    .themeIcon(.small)
                    .foregroundStyle(accessoryColor(accessory, highlighted))
                    .accessibilityHidden(true)
            case .progress(_, let draw):
                draw(highlighted)
                    .accessibilityHidden(true)
            }
        }

        @ViewBuilder
        private func line(_ index: Int) -> some View {
            switch level.drawn[index] {
            case .divider:
                MacDivider()
                    .padding(.horizontal, 7)
                    .frame(height: MacMenuMetrics.dividerHeight)
            case .header(let title):
                Text(title)
                    .themeText(.detail)
                    .foregroundStyle(Theme.textSecondary)
                    .padding(.leading, ThemeSpace.related)
                    .frame(
                        maxWidth: .infinity,
                        minHeight: MacMenuMetrics.headerHeight,
                        maxHeight: MacMenuMetrics.headerHeight,
                        alignment: .leading
                    )
            case .note(let words):
                Text(verbatim: words)
                    .themeText(.body)
                    .foregroundStyle(Theme.textSecondary)
                    .padding(.horizontal, ThemeSpace.fieldInset)
                    .frame(
                        maxWidth: MacMenuMetrics.detailWidth
                            - 2 * MacMenuMetrics.padding,
                        alignment: .leading
                    )
                    .frame(height: MacMenuMetrics.noteHeight(words))
            case .item(let item):
                row(
                    index,
                    title: item.title,
                    image: item.image,
                    detail: item.detail,
                    checked: item.isChecked,
                    disabled: item.isDisabled,
                    link: item.isLink,
                    submenu: false
                )
            case .submenu(let submenu):
                row(
                    index,
                    title: submenu.title,
                    checked: false,
                    disabled: false,
                    submenu: true,
                    accessory: submenu.accessory
                )
            }
        }

        private func row(
            _ index: Int,
            title: String,
            image: MacMenuImage? = nil,
            detail: MacMenuDetail? = nil,
            checked: Bool,
            disabled: Bool,
            link: Bool = false,
            submenu: Bool,
            accessory: MacMenuAccessory? = nil
        ) -> some View {
            let highlighted = level.highlighted == index && !disabled
            // A line whose value is still being read can't be chosen yet,
            // and draws as a line that can, as the boards draw it.
            let dimmed = disabled && detail != .spinner
            let rowHeight = MacMenuMetrics.height(of: level.drawn[index])
            // A line with a detail puts its mark beside its title, a line's
            // space down, a related space from its words, as the board's
            // source menu does.
            return HStack(
                alignment: detail == nil ? .center : .top,
                spacing: detail == nil ? ThemeSpace.compact : ThemeSpace.related
            ) {
                mark(checked, beside: detail == nil ? 0 : ThemeSpace.line)
                content(
                    title,
                    image,
                    detail,
                    detailColor: dimmed
                        ? Theme.textTertiary
                        : highlighted ? Theme.onFill : Theme.textSecondary
                )
                if submenu {
                    // The words end an edge space plus the line's own gap
                    // before what follows, as the board's submenu line does.
                    Spacer(minLength: ThemeSpace.edge - ThemeSpace.compact)
                    if let accessory {
                        accessoryGlyph(accessory, highlighted)
                    }
                    Image(systemName: "chevron.forward")
                        .themeIcon(.badge)
                        .accessibilityHidden(true)
                }
            }
            .themeText(link ? .detail : .body)
            .padding(.leading, ThemeSpace.related)
            // A pop-up's lines end an edge space from the face, and the
            // board's source menu ends its lines a related space from it.
            .padding(
                .trailing,
                kind == .popUp ? ThemeSpace.edge : ThemeSpace.related
            )
            .frame(
                maxWidth: .infinity,
                minHeight: rowHeight,
                maxHeight: rowHeight,
                alignment: .leading
            )
            .foregroundStyle(
                dimmed
                    ? Theme.textTertiary
                    : highlighted
                        ? Theme.onFill
                        : link ? Theme.textSecondary : Theme.textPrimary
            )
            .allowsHitTesting(false)
            // The highlight, hover and tap sit in a layer accessibility
            // skips: on the words themselves they would make the whole line
            // one element, as tall as the line, where the board's menu item
            // holds its text as an element of its own.
            .background {
                RoundedRectangle(
                    cornerRadius: MacMenuMetrics.itemCornerRadius
                )
                .fill(highlighted ? accent.buttonColor : Color.clear)
                .contentShape(Rectangle())
                .help(accessory?.help ?? "")
                .onHover { hover(index, $0) }
                .onTapGesture { if !disabled { pick(index) } }
                .accessibilityHidden(true)
            }
        }
    }

    /// The parts of a line that read nothing of the face's state.
    extension MacMenuFace {
        /// A line's image, or its words when it has none.
        @ViewBuilder
        private func content(
            _ title: String,
            _ image: MacMenuImage?,
            _ detail: MacMenuDetail?,
            detailColor: Color
        ) -> some View {
            switch image {
            case .spinner:
                MacSpinner.glyph
            case .view(let view):
                view
            case nil:
                words(title, detail, detailColor: detailColor)
            }
        }

        /// A line's title, with its detail under it when it has one. A
        /// line with a detail sets both in detail type, its title at a row
        /// title's weight, as the board's source menu does.
        @ViewBuilder
        private func words(
            _ title: String,
            _ detail: MacMenuDetail?,
            detailColor: Color
        ) -> some View {
            if let detail {
                VStack(alignment: .leading, spacing: ThemeSpace.line) {
                    Text(verbatim: title)
                        .lineLimit(1)
                        .themeText(.detail)
                        .fontWeight(ThemeText.rowTitle.weight)
                    detailLine(detail)
                        .themeText(.detail, line: .body)
                        .foregroundStyle(detailColor)
                }
            }
            else {
                Text(verbatim: title)
                    .lineLimit(1)
            }
        }

        @ViewBuilder
        private func detailLine(_ detail: MacMenuDetail) -> some View {
            switch detail {
            case .text(let words):
                // A value wraps within the board's menu width and ends in an
                // ellipsis after four lines.
                Text(verbatim: words)
                    .lineLimit(MacMenuMetrics.detailLines)
                    .frame(
                        maxWidth: MacMenuMetrics.detailTextWidth,
                        alignment: .leading
                    )
            case .spinner:
                MacSpinner()
                    .padding(.vertical, ThemeSpace.inline)
            }
        }

        /// The check of a checked line, `down` from the line's top; an
        /// unchecked line keeps its room. A stack, which keeps its width with
        /// no mark in it: an empty view drawn with a frame takes no room, and
        /// the words of unchecked lines would sit left of the checked line's.
        private func mark(_ checked: Bool, beside down: CGFloat) -> some View {
            ZStack {
                if checked {
                    Image(systemName: "checkmark")
                        .themeIcon(.chip)
                }
            }
            .frame(width: MacMenuMetrics.markWidth)
            .padding(.top, down)
            .accessibilityHidden(true)
        }
    }

    /// The face in its panel, drawn in the tone, accent and appearance of
    /// the window it opened from.
    struct MacMenuPanelContent: View {
        @CountsBody(MacMenuPanelContent.self)
        private var countsBody

        let level: MacMenuLevel
        let kind: MacMenuKind
        let appearance: HostedAppearance
        let colorScheme: ColorScheme
        let layoutDirection: LayoutDirection
        let hover: (Int, Bool) -> Void
        let pick: (Int) -> Void

        var body: some View {
            MacMenuFace(
                level: level,
                kind: kind,
                readsLines: false,
                hover: hover,
                pick: pick
            )
            .padding(MacMenuMetrics.shadowRoom)
            .hostedAppearance(appearance)
            .environment(\.colorScheme, colorScheme)
            .environment(\.layoutDirection, layoutDirection)
            .countsLayout(countsBody)
        }
    }
#endif

#if canImport(AppKit)
    /// A menu's face drawn in place, as it is when open, for captures and
    /// shots; the app's menus draw it in a panel.
    public struct MacMenuInPlace: View {
        @CountsBody(MacMenuInPlace.self)
        private var countsBody

        let entries: [MacMenuEntry]
        let highlighted: Int?
        let kind: MacMenuKind

        public init(
            @MacMenuBuilder _ entries: () -> [MacMenuEntry],
            highlighted: Int? = nil,
            kind: MacMenuKind = .menu
        ) {
            self.entries = entries()
            self.highlighted = highlighted
            self.kind = kind
        }

        public var body: some View {
            MacMenuFace(
                level: MacMenuLevel(entries: entries, highlighted: highlighted),
                kind: kind,
                readsLines: true,
                hover: { _, _ in },
                pick: { _ in }
            )
            // An open menu is a window of its own, which VoiceOver reads
            // after the window it opens over, and after a sheet or popover
            // there (which a shot reads at -1).
            .accessibilitySortPriority(-2)
            .countsLayout(countsBody)
        }
    }
#endif
