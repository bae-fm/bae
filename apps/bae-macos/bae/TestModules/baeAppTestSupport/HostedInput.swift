import AppKit
import Testing

@testable import BaeKitViews
@testable import ShotsHarness
@testable import baeTestSupport

/// Input for a view hosted by `SnapshotTestSupport.withHostedWindow`: clicks,
/// keys, presses and focus changes, each made and handled inside an
/// autorelease pool of its own.
///
/// AppKit autoreleases the events it makes and handles, and each holds the
/// window it is addressed to and whatever it hit. Under Swift Testing
/// nothing drains the pool those land in until the whole run ends; made and
/// handled here, each is let go as soon as it has been delivered.
@MainActor
enum HostedInput {
    /// The hosted windows a press was sent to.
    private static var pressedWindows: Set<ObjectIdentifier> = []

    /// Whether a press was sent into `window`, which may have started a
    /// gesture whose timer is still to fire. Forgets the window.
    static func wasPressed(_ window: NSWindow) -> Bool {
        pressedWindows.remove(ObjectIdentifier(window)) != nil
    }

    /// The last click or press that `click`, `press` or `track` made in a
    /// window, nil once `forgetLastClick` has run and until the next.
    private(set) static var lastClick: LastClick?

    static func forgetLastClick() { lastClick = nil }

    /// Runs `send`, which clicks or presses at `point` in `window`'s
    /// coordinates, and records it as the last click. `views` are the views
    /// it reaches, the first one first.
    private static func recordingClick(
        at point: NSPoint,
        in window: NSWindow,
        reaching views: [NSView],
        _ send: () throws -> Void
    ) rethrows {
        // The click can take its views out of the window.
        let names = views.map { String(describing: Swift.type(of: $0)) }
        try send()
        lastClick = LastClick(at: point, in: window, views: names)
    }

    /// Windows left open for the rest of the run with the host they hold.
    private static var kept: [NSWindow] = []

    /// Hold `window` and its host for the rest of the run.
    ///
    /// A gesture's timer reaches the host without owning it, and AppKit
    /// gives no notice when it has fired, so a host let go before it fires
    /// could take the process down. The host is kept instead, showing
    /// nothing, and the window is out of sight.
    static func keep(_ window: NSWindow) {
        kept.append(window)
    }

    private static func pressed(_ window: NSWindow) {
        pressedWindows.insert(ObjectIdentifier(window))
    }

    /// A press and release of the left button at `point` in `window`'s
    /// coordinates, as the `count`th click of a sequence, with `modifiers`
    /// held.
    static func click(
        at point: NSPoint,
        in window: NSWindow,
        count: Int = 1,
        modifiers: NSEvent.ModifierFlags = []
    ) throws {
        try autoreleasepool {
            try recordingClick(
                at: point,
                in: window,
                reaching: views(under: point, in: window)
            ) {
                for type in [NSEvent.EventType.leftMouseDown, .leftMouseUp] {
                    window.sendEvent(
                        try mouseEvent(
                            type,
                            at: point,
                            in: window,
                            count: count,
                            modifiers: modifiers
                        )
                    )
                }
            }
        }
    }

    /// A click at `point` in `view`'s own coordinates.
    static func click(
        at point: NSPoint,
        in view: NSView,
        count: Int = 1
    ) throws {
        let window = try #require(view.window)
        try click(
            at: view.convert(point, to: nil),
            in: window,
            count: count
        )
    }

    /// A double click at `point` in `window`'s coordinates.
    static func doubleClick(at point: NSPoint, in window: NSWindow) throws {
        for count in 1...2 {
            try click(at: point, in: window, count: count)
        }
    }

    /// Press what is drawn at `point` in `window`'s coordinates: the enabled
    /// control there through its own action, since SwiftUI's native buttons
    /// run no mouse-tracking loop for a synthetic click, and a click where
    /// there is no control.
    static func press(at point: NSPoint, in window: NSWindow) throws {
        let content = try #require(window.contentView)
        let control = SnapshotTestSupport.descendants(of: content)
            .compactMap { $0 as? NSControl }
            .first {
                $0.isEnabled && $0.convert($0.bounds, to: nil).contains(point)
            }
        if let control {
            press(control)
        }
        else {
            try click(at: point, in: window)
        }
    }

    /// `control` pressed through its own action.
    static func press(_ control: NSControl) {
        autoreleasepool {
            guard let window = control.window else {
                control.performClick(nil)
                return
            }
            pressed(window)
            let bounds = control.bounds
            recordingClick(
                at: control.convert(
                    NSPoint(x: bounds.midX, y: bounds.midY),
                    to: nil
                ),
                in: window,
                reaching: views(from: control)
            ) {
                control.performClick(nil)
            }
        }
    }

    /// The keys the tests press: what each types and which key it is.
    enum Key {
        case `return`, escape, space, leftArrow, rightArrow, downArrow, upArrow
        case end
        /// The keys the main menu's shortcuts and the search field are sent.
        case a, i, l, s, w, one, two, comma, slash, delete, forwardDelete, tab

        var characters: String {
            switch self {
            case .return: "\r"
            case .escape: "\u{1b}"
            case .space: " "
            case .leftArrow:
                String(
                    utf16CodeUnits: [UInt16(NSLeftArrowFunctionKey)],
                    count: 1
                )
            case .rightArrow:
                String(
                    utf16CodeUnits: [UInt16(NSRightArrowFunctionKey)],
                    count: 1
                )
            case .downArrow:
                String(
                    utf16CodeUnits: [UInt16(NSDownArrowFunctionKey)],
                    count: 1
                )
            case .upArrow:
                String(
                    utf16CodeUnits: [UInt16(NSUpArrowFunctionKey)],
                    count: 1
                )
            case .end:
                String(
                    utf16CodeUnits: [UInt16(NSEndFunctionKey)],
                    count: 1
                )
            case .a: "a"
            case .i: "i"
            case .l: "l"
            case .s: "s"
            case .w: "w"
            case .comma: ","
            case .one: "1"
            case .two: "2"
            case .slash: "/"
            case .delete: "\u{7f}"
            case .forwardDelete:
                String(utf16CodeUnits: [UInt16(NSDeleteFunctionKey)], count: 1)
            case .tab: "\t"
            }
        }

        var code: UInt16 {
            switch self {
            case .return: 36
            case .escape: 53
            case .space: 49
            case .leftArrow: 123
            case .rightArrow: 124
            case .downArrow: 125
            case .upArrow: 126
            case .end: 119
            case .a: 0
            case .i: 34
            case .l: 37
            case .s: 1
            case .w: 13
            case .comma: 43
            case .one: 18
            case .two: 19
            case .slash: 44
            case .delete: 51
            case .forwardDelete: 117
            case .tab: 48
            }
        }
    }

    /// Pastes `text` into `editor` as Paste does, from a pasteboard of the
    /// test's own, which leaves the person's clipboard as it was.
    static func paste(_ text: String, into editor: NSTextView) throws {
        let pasteboard = NSPasteboard.withUniqueName()
        defer { pasteboard.releaseGlobally() }
        pasteboard.setString(text, forType: .string)
        try #require(editor.readSelection(from: pasteboard, type: .string))
    }

    /// The Edit menu's Undo.
    static func undo(in window: NSWindow) throws {
        try sendUpTheChain("undo:", in: window)
    }

    /// The Edit menu's Redo.
    static func redo(in window: NSWindow) throws {
        try sendUpTheChain("redo:", in: window)
    }

    /// The Edit menu's Select All.
    static func selectAll(in window: NSWindow) throws {
        try sendUpTheChain("selectAll:", in: window)
    }

    /// Sends `action` up from `window`'s first responder, as a menu command
    /// does. A hosted window is never key, so the menu can't reach it.
    private static func sendUpTheChain(
        _ action: String,
        in window: NSWindow
    ) throws {
        let responder = try #require(window.firstResponder)
        autoreleasepool {
            #expect(responder.tryToPerform(Selector(action), with: nil))
        }
    }

    /// The keyboard focus moved to the next control, as Tab moves it: the
    /// key view loop of `window` stepped once.
    static func selectNextKey(in window: NSWindow) {
        autoreleasepool { window.selectNextKeyView(nil) }
    }

    /// A press of `key` delivered to `window`.
    static func keyDown(_ key: Key, in window: NSWindow) throws {
        let timestamp = ProcessInfo.processInfo.systemUptime
        try sendKey(key.characters, code: key.code, in: window, at: timestamp)
    }

    /// Sends one key event for each typed character, each at `timestamp`.
    /// AppKit's type selection reads the events' times to join letters into
    /// one run of typing or start another.
    static func type(
        _ text: String,
        in window: NSWindow,
        at timestamp: TimeInterval = ProcessInfo.processInfo.systemUptime
    ) throws {
        for character in text {
            try sendKey(String(character), code: 0, in: window, at: timestamp)
        }
    }

    private static func sendKey(
        _ characters: String,
        code: UInt16,
        in window: NSWindow,
        at timestamp: TimeInterval
    ) throws {
        try autoreleasepool {
            window.sendEvent(
                try keyEvent(characters, code: code, in: window, at: timestamp)
            )
        }
    }

    /// A press of `key` offered to `view` as a key equivalent, and whether
    /// it took it.
    @discardableResult
    static func keyEquivalent(_ key: Key, in view: NSView) throws -> Bool {
        let window = try #require(view.window)
        let timestamp = ProcessInfo.processInfo.systemUptime
        return try autoreleasepool {
            view.performKeyEquivalent(
                with: try keyEvent(
                    key.characters,
                    code: key.code,
                    in: window,
                    at: timestamp
                )
            )
        }
    }

    /// `responder` made `window`'s first responder, or no responder at all
    /// for `nil`, and whether the window accepted it.
    @discardableResult
    static func focus(_ responder: NSResponder?, in window: NSWindow) -> Bool {
        autoreleasepool { window.makeFirstResponder(responder) }
    }

}

extension HostedInput {
    /// Asks `field`, which is being edited, about an edit that puts `text`
    /// before what it shows, as its editor does before an edit, with the
    /// editor refusing every change to its text from then on.
    static func askRefusingEditor(
        of field: NSTextField,
        toInsert text: String
    ) throws {
        let editor = try #require(field.currentEditor() as? NSTextView)
        let delegate = try #require(field as? any NSTextViewDelegate)
        editor.isEditable = false
        _ = delegate.textView?(
            editor,
            shouldChangeTextIn: NSRange(location: 0, length: 0),
            replacementString: text
        )
    }
}

extension HostedInput {
    /// A press of `control` at `point` in its window's coordinates, with
    /// `modifiers` held, that runs the control's own mouse-tracking loop to
    /// its release, as a person's press of a slider or a table's row does.
    ///
    /// The release is queued for the loop to take, with no window, at a
    /// screen point equal to `point`: an event with no window carries its
    /// location as given, which the control reads as a point in its window.
    ///
    /// A loop that ends without taking the release — it also reads the real
    /// mouse, whose button is up — leaves it queued, and the app's own event
    /// handling would take it later, outside any pool here; so whatever
    /// release is left is taken off the queue. The last event the app took is kept as its current event, so
    /// a windowless one is taken last in its place.
    static func track(
        _ control: NSControl,
        at point: NSPoint,
        modifiers: NSEvent.ModifierFlags = []
    ) throws {
        let window = try #require(control.window)
        try track(
            at: point,
            modifiers: modifiers,
            in: window,
            reaching: views(from: control)
        ) {
            control.mouseDown(with: $0)
        }
    }

    /// A press on the heading of the table's column at `column`, sent to the
    /// table's header view, whose own tracking takes the release as a click,
    /// as `track(_:at:modifiers:)` sends a press to a control.
    static func click(
        headingOf column: Int,
        in table: NSTableView
    ) throws {
        let window = try #require(table.window)
        let header = try #require(table.headerView)
        try track(
            at: middle(ofHeading: column, in: header),
            in: window,
            reaching: views(from: header)
        ) {
            header.mouseDown(with: $0)
        }
    }

    /// A press on the heading of the table's column titled `title`.
    static func click(
        headingTitled title: String,
        in table: NSTableView
    ) throws {
        let index = try #require(
            table.tableColumns.firstIndex { $0.title == title },
            "the table has no column titled \(title)"
        )
        try click(headingOf: index, in: table)
    }

    /// The middle of the heading of the column at `column`, in the
    /// coordinates of the header's window.
    static func middle(
        ofHeading column: Int,
        in header: NSTableHeaderView
    ) -> NSPoint {
        let rect = header.headerRect(ofColumn: column)
        return header.convert(NSPoint(x: rect.midX, y: rect.midY), to: nil)
    }

    /// Queue each release before sending its press. NSTableView can wait
    /// for the release inside mouseDown, before the window returns.
    static func doubleClick(row: Int, in table: NSTableView) throws {
        try click(row: row, in: table)
        try click(row: row, in: table, count: 2)
    }

    /// A double click at `point` in `window`'s coordinates on a view that
    /// tracks each press inside its own `mouseDown`, such as a table's
    /// header: each release waits in the queue before its press is sent.
    static func trackedDoubleClick(
        at point: NSPoint,
        in window: NSWindow
    ) throws {
        for count in 1...2 {
            try track(
                at: point,
                count: count,
                in: window,
                reaching: views(under: point, in: window)
            ) {
                window.sendEvent($0)
            }
        }
    }

    /// A press on the visible part of `row`, with its click count. When the
    /// table scrolls horizontally the full row's center can lie in the next pane.
    ///
    /// AppKit's table drops a press in a window that can become key and is
    /// not, unless Command is held, so such a press throws
    /// `RowPressWithoutKeyFocus`. A window loses the key focus while the app
    /// stays active when another process takes it, as the panel in which macOS
    /// checks a new program does.
    static func click(
        row: Int,
        in table: NSTableView,
        count: Int = 1,
        modifiers: NSEvent.ModifierFlags = []
    ) throws {
        let window = try #require(table.window)
        if window.canBecomeKey, !window.isKeyWindow,
            !modifiers.contains(.command)
        {
            throw RowPressWithoutKeyFocus(
                keyWindow: NSApp.keyWindow.map(KeyFocusCheck.describe)
            )
        }
        let rect = table.rect(ofRow: row).intersection(table.visibleRect)
        try #require(!rect.isEmpty, "The table does not show row \(row).")
        let point = table.convert(
            NSPoint(x: rect.midX, y: rect.midY),
            to: nil
        )
        try track(
            at: point,
            count: count,
            modifiers: modifiers,
            in: window,
            reaching: views(under: point, in: window)
        ) {
            window.sendEvent($0)
        }
    }

    /// Sends a press through the window while its slider consumes the
    /// queued movement and release.
    static func track(
        in window: NSWindow,
        at point: NSPoint,
        draggedTo drag: NSPoint,
        releasedAt end: NSPoint
    ) throws {
        try track(
            at: point,
            movement: (drag, end),
            in: window,
            reaching: views(under: point, in: window)
        ) {
            window.sendEvent($0)
        }
    }

    private static func track(
        at point: NSPoint,
        movement: (draggedTo: NSPoint, releasedAt: NSPoint)? = nil,
        count: Int = 1,
        modifiers: NSEvent.ModifierFlags = [],
        in window: NSWindow,
        reaching views: [NSView],
        begin: (NSEvent) -> Void
    ) throws {
        try autoreleasepool {
            NSApp.postEvent(
                try mouseEvent(
                    .leftMouseUp,
                    at: movement?.releasedAt ?? point,
                    in: nil,
                    count: count,
                    modifiers: modifiers
                ),
                atStart: true
            )
            if let movement {
                NSApp.postEvent(
                    try mouseEvent(
                        .leftMouseDragged,
                        at: movement.draggedTo,
                        in: nil
                    ),
                    atStart: true
                )
            }
            let press = try mouseEvent(
                .leftMouseDown,
                at: point,
                in: window,
                count: count,
                modifiers: modifiers
            )
            recordingClick(at: point, in: window, reaching: views) {
                begin(press)
            }
            while NSApp.nextEvent(
                matching: [.leftMouseDragged, .leftMouseUp],
                until: nil,
                inMode: .eventTracking,
                dequeue: true
            ) != nil {}
            try takeWindowlessEvent()
        }
    }

    /// Makes an event with no window the app's current event. The app keeps
    /// the last event it took, and an event keeps the window it is addressed
    /// to.
    private static func takeWindowlessEvent() throws {
        let windowless = try #require(
            NSEvent.otherEvent(
                with: .applicationDefined,
                location: .zero,
                modifierFlags: [],
                timestamp: 0,
                windowNumber: 0,
                context: nil,
                subtype: 0,
                data1: 0,
                data2: 0
            )
        )
        NSApp.postEvent(windowless, atStart: true)
        _ = NSApp.nextEvent(
            matching: .applicationDefined,
            until: nil,
            inMode: .default,
            dequeue: true
        )
    }

    /// The pointer moved into `view` at `point`, in `window`'s coordinates,
    /// as `view`'s tracking areas hear it. The system pointer stays where it
    /// is.
    static func hover(
        at point: NSPoint,
        in view: NSView,
        of window: NSWindow
    ) throws {
        try crossTrackingAreas(.mouseEntered, at: point, in: view, of: window)
    }

    /// The pointer left `view`, which it had entered (`hover`), for a point
    /// outside `window`.
    static func leave(_ view: NSView, of window: NSWindow) throws {
        try crossTrackingAreas(
            .mouseExited,
            at: NSPoint(x: -1, y: -1),
            in: view,
            of: window
        )
    }

    /// Puts the pointer at `point` and sends `view` the enter or exit event of
    /// each of its tracking areas that hears them.
    private static func crossTrackingAreas(
        _ type: NSEvent.EventType,
        at point: NSPoint,
        in view: NSView,
        of window: NSWindow
    ) throws {
        let pointed = try #require(window as? any PointerAnsweringWindow)
        pointed.pointer = point
        let areas = view.trackingAreas.filter {
            $0.options.contains(.mouseEnteredAndExited)
        }
        try #require(!areas.isEmpty, "\(view) tracks no pointer")
        try autoreleasepool {
            for area in areas {
                // SwiftUI reads the event's tracking area. AppKit documents
                // no way to make an enter or exit event of a tracking area:
                // `enterExitEvent` takes only a tracking number. AppKit finds
                // the area when the number is the area's address, which is
                // undocumented, and moving the system pointer instead would
                // move it on the Mac of the person who runs the tests.
                let number = Int(
                    bitPattern: Unmanaged.passUnretained(area).toOpaque()
                )
                let crossing = try #require(
                    NSEvent.enterExitEvent(
                        with: type,
                        location: point,
                        modifierFlags: [],
                        timestamp: ProcessInfo.processInfo.systemUptime,
                        windowNumber: window.windowNumber,
                        context: nil,
                        eventNumber: 0,
                        trackingNumber: number,
                        userData: nil
                    )
                )
                try #require(
                    crossing.trackingArea === area,
                    "AppKit no longer finds a tracking area by its address"
                )
                if type == .mouseEntered {
                    view.mouseEntered(with: crossing)
                }
                else {
                    view.mouseExited(with: crossing)
                }
            }
        }
    }

    /// The pointer moved on to `point`, in `window`'s coordinates, within
    /// `view`, which it had entered (`hover`).
    static func move(
        to point: NSPoint,
        in view: NSView,
        of window: NSWindow
    ) throws {
        let pointed = try #require(window as? any PointerAnsweringWindow)
        pointed.pointer = point
        try autoreleasepool {
            view.mouseMoved(
                with: try mouseEvent(.mouseMoved, at: point, in: window)
            )
        }
    }

    static func sendPointer(
        _ type: NSEvent.EventType,
        at point: NSPoint,
        in window: NSWindow
    ) throws {
        try autoreleasepool {
            window.sendEvent(try mouseEvent(type, at: point, in: window))
        }
    }

    /// Sends a wheel event that moves what is under `point` by `distance`,
    /// both in `window`'s coordinates, and returns it. `phase` is the scroll
    /// gesture's `CGScrollPhase`, nil for a wheel with no gesture.
    /// AppKit takes the speed of a gesture, with which the view coasts on once
    /// it ends, from the events' `time`s since the Mac started. A `CGEvent`
    /// made in the app carries no window, and `NSEvent` takes its location as
    /// a point on the screen: the location is the point in the window's
    /// coordinates, which `window.sendEvent` reads it as.
    @discardableResult
    static func sendScroll(
        _ distance: CGSize,
        at point: NSPoint,
        in window: NSWindow,
        phase: CGScrollPhase? = nil,
        time: TimeInterval = ProcessInfo.processInfo.systemUptime
    ) throws -> NSEvent {
        try autoreleasepool {
            let primary = try #require(NSScreen.screens.first).frame
            let wheel = try #require(
                CGEvent(
                    scrollWheelEvent2Source: nil,
                    units: .pixel,
                    wheelCount: 2,
                    wheel1: Int32(-distance.height),
                    wheel2: Int32(distance.width),
                    wheel3: 0
                )
            )
            wheel.location = CGPoint(x: point.x, y: primary.maxY - point.y)
            if let phase {
                wheel.setIntegerValueField(
                    .scrollWheelEventScrollPhase,
                    value: Int64(phase.rawValue)
                )
            }
            wheel.timestamp = CGEventTimestamp(time * 1_000_000_000)
            let event = try #require(NSEvent(cgEvent: wheel))
            window.sendEvent(event)
            return event
        }
    }

    /// A mouse event at `point` in `window`, which it marks as pressed, or
    /// with no window for `nil`, at `point` as given.
    static func mouseEvent(
        _ type: NSEvent.EventType,
        at point: NSPoint,
        in window: NSWindow?,
        count: Int = 1,
        modifiers: NSEvent.ModifierFlags = []
    ) throws -> NSEvent {
        if let window { pressed(window) }
        return try #require(
            NSEvent.mouseEvent(
                with: type,
                location: point,
                modifierFlags: modifiers,
                timestamp: ProcessInfo.processInfo.systemUptime,
                windowNumber: window?.windowNumber ?? 0,
                context: nil,
                eventNumber: 0,
                clickCount: count,
                pressure: type == .leftMouseUp ? 0 : 1
            )
        )
    }

    private static func keyEvent(
        _ characters: String,
        code: UInt16,
        in window: NSWindow,
        at timestamp: TimeInterval
    ) throws -> NSEvent {
        try #require(
            NSEvent.keyEvent(
                with: .keyDown,
                location: .zero,
                modifierFlags: [],
                timestamp: timestamp,
                windowNumber: window.windowNumber,
                context: nil,
                characters: characters,
                charactersIgnoringModifiers: characters,
                isARepeat: false,
                keyCode: code
            )
        )
    }
}

/// A press on a table's row that the table would drop, since its window can
/// become key and is not.
struct RowPressWithoutKeyFocus: Error, CustomStringConvertible {
    /// The type of the app's key window and of its content, or nil when the
    /// app has none.
    let keyWindow: String?

    var description: String {
        let key =
            keyWindow.map { "the app's key window is \($0)" }
            ?? "the app has no key window"
        return
            "the table's window lost the key focus, so the table would drop the press: \(key)"
    }
}

/// Events sent through AppKit's application-level routing, which the
/// application's event monitors see.
@MainActor
extension HostedInput {
    /// Chooses the line titled `line` of the system menu a right click at
    /// `location` in `window`'s coordinates opens: the view under the click
    /// gives the menu, and the line runs as the main menu's lines do. A menu
    /// opened on screen tracks the mouse in a loop of its own, which no event
    /// sent to the window ends, so the menu is not opened.
    static func chooseFromContextMenu(
        _ line: String,
        at location: NSPoint,
        in window: NSWindow
    ) throws {
        try autoreleasepool {
            let event = try mouseEvent(
                .rightMouseDown,
                at: location,
                in: window
            )
            let menu = try #require(
                views(under: location, in: window).lazy
                    .compactMap { $0.menu(for: event) }.first,
                "a right click at \(location) opens no menu"
            )
            let index = menu.indexOfItem(withTitle: line)
            try #require(
                index >= 0,
                "the menu lists \(menu.items.map(\.title))"
            )
            menu.performActionForItem(at: index)
        }
    }

    /// A click at `point` in `window`'s coordinates through AppKit's
    /// application-level routing, which the application's event monitors see.
    static func dispatchClick(at point: NSPoint, in window: NSWindow) throws {
        try autoreleasepool {
            for type in [NSEvent.EventType.leftMouseDown, .leftMouseUp] {
                NSApp.sendEvent(try mouseEvent(type, at: point, in: window))
            }
        }
    }

    /// Sends a key through AppKit's application-level routing, as pressed at
    /// `timestamp`.
    static func dispatch(
        _ key: Key,
        in window: NSWindow,
        at timestamp: TimeInterval = ProcessInfo.processInfo.systemUptime
    ) throws {
        try dispatchKey(
            key.characters,
            code: key.code,
            in: window,
            at: timestamp
        )
    }

    /// Sends `character`, typed at `timestamp`, through AppKit's
    /// application-level routing.
    static func dispatch(
        typing character: Character,
        in window: NSWindow,
        at timestamp: TimeInterval
    ) throws {
        try dispatchKey(String(character), code: 0, in: window, at: timestamp)
    }

    private static func dispatchKey(
        _ characters: String,
        code: UInt16,
        in window: NSWindow,
        at timestamp: TimeInterval
    ) throws {
        try autoreleasepool {
            NSApp.sendEvent(
                try keyEvent(
                    characters,
                    code: code,
                    in: window,
                    at: timestamp
                )
            )
        }
    }
}

@MainActor
extension HostedInput {
    /// Clicks the node at its center, using the parent tree's coordinates for a sheet.
    static func click(
        _ node: AccessibilityTree.Node,
        in window: NSWindow,
        xOffset: CGFloat = 0
    ) throws {
        try click(at: point(of: node, in: window, xOffset: xOffset), in: window)
    }

    static func press(_ node: AccessibilityTree.Node, in window: NSWindow)
        throws
    {
        try press(at: point(of: node, in: window, xOffset: 0), in: window)
    }

    /// Where a click on `node` lands, in `window`'s coordinates.
    static func point(
        of node: AccessibilityTree.Node,
        in window: NSWindow,
        xOffset: CGFloat
    ) -> NSPoint {
        let root = window.sheetRoot
        var point = node.center(in: root)
        point.x += xOffset
        return window.convertPoint(
            fromScreen: root.convertPoint(toScreen: point)
        )
    }
}

extension HostedInput {
    /// A press of `key` in `window`, which the application takes from its
    /// queue as it takes the person's, so that the press is the app's current
    /// event: a sheet's default button takes a text field's Return only then.
    static func queuedPress(_ key: Key, in window: NSWindow) throws {
        let timestamp = ProcessInfo.processInfo.systemUptime
        try autoreleasepool {
            try sendThroughQueue(
                try keyEvent(
                    key.characters,
                    code: key.code,
                    in: window,
                    at: timestamp
                )
            )
        }
    }

    /// Posts `event` at the start of the application's queue, takes it back
    /// and sends it, as the application takes the person's events: `event` is
    /// then the app's current event while the app handles it, and local event
    /// monitors see it.
    static func sendThroughQueue(_ event: NSEvent) throws {
        NSApp.postEvent(event, atStart: true)
        NSApp.sendEvent(try queued(event.type))
    }

    /// The event of `type` that the application's queue gives next.
    static func queued(_ type: NSEvent.EventType) throws -> NSEvent {
        try #require(
            NSApp.nextEvent(
                matching: NSEvent.EventTypeMask(type: type),
                until: nil,
                inMode: .default,
                dequeue: true
            )
        )
    }
}

extension HostedInput {
    /// Enough letters that, typed without a display frame between them,
    /// several arrive within one.
    static let lettersTypedAtOnce = String(
        repeating: "abcdefghijklmnopqrstuvwxyz",
        count: 2
    )

    /// Types `text` into `editor` one letter at a time, as the keyboard edits
    /// it, and waits after each on `reached`, which gets the text typed so
    /// far. A wait that ends on a recorded event, not on the screen, lets no
    /// display frame pass, so letters arrive together.
    static func insertEachLetter(
        _ text: String,
        into editor: NSTextView,
        reached: @MainActor (_ typed: String) async throws -> Void
    ) async throws {
        var typed = ""
        for letter in text {
            editor.insertText(
                String(letter),
                replacementRange: editor.selectedRange()
            )
            typed.append(letter)
            try await reached(typed)
        }
    }
}
