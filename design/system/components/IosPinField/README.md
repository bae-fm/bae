# IosPinField

A code the person reads off a receiver's screen and types: one box per digit (`digits`, which core states). The field rings the box where the next digit goes while it is `focused`, and shows each digit as the person types it. `state` is normal, focused, error or off. What's wrong (`error`) goes under the boxes in red, and `waiting` names a wait under them after a spinner.

**In the code:** iOS: `IosPinField` (`apps/bae-ios/bae/Modules/IosComponents/IosPinField.swift`).
