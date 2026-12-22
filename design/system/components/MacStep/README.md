# MacStep

A window that walks through one step of joining or adding a device. It sits centred in the welcome window: a headline, an optional line under it in secondary text, then the step's own content (a field, a code) and its buttons in `MacStepActions`, a section apart. A button follows what it acts on rather than sitting at the window's foot. The same shape as Android's `AndroidStep`.

The welcome window has no title bar text, so the headline is the only place that says where you are.

A headline balances its lines, so they come out near equal in width, in any language. The line under it wraps as macOS wraps text and keeps its last line from holding one word alone.

**In the code:** macOS: `MacStep` (`apps/bae-macos/bae/Modules/MacComponents/MacStep.swift`), headline and line as AppKit text views: the headline at the narrowest width that keeps its number of lines, the line with `lineBreakStrategy = .pushOut`.
