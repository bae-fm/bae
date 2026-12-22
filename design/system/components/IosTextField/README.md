# IosTextField

A text field as a row of an `IosList`: its `value`, or its `placeholder` in tertiary text. `focused` draws the caret after the value; `title` names the field at the row's start, as a form row does, in a column 120 points wide, or `titleWidth` for a set of fields whose longest title needs more; `secret` draws the value as dots; `code` draws a restore code or invite in monospaced groups of four over several lines; `off` draws the field turned off: it takes no typing, and its value looks the same; a board that draws a field focused draws the keyboard up (`IosScreen` with `keyboard`).

**In the code:** iOS: `IosTextField` (`apps/bae-ios/bae/Modules/IosComponents/IosTextField.swift`), a SwiftUI text field with the system's caret while it has focus; its `kind` is `secret` or `code`, and a code's caller groups it with the bridge's `codeInGroups`.
