# IosNotice

A notice in a screen: the tone's glyph (`tone`: neutral, info, success, warning, danger), its `title`, a `subtitle` saying what to do, and its buttons under the words: `action`, a plain button in the accent, with `secondary` before it, a neutral button beside an action and a plain one alone. `quiet` drops the fill, and `dismiss` adds the × that closes it. `compact` with `layout: 'centered'` takes only the height of its words and buttons, for the notice under a list whose tail failed to load. `layout: 'centered'` centres a notice that stands for a whole view that failed, its primary a tinted button. `stage` draws it in the stage's text colours, on the gallery's dark backdrop.

**In the code:** iOS: `IosNotice` (`apps/bae-ios/bae/Modules/IosComponents/IosNotice.swift`).
