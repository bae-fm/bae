# MacTitleBar

The main window's title bar: the section tabs (`MacSectionTabs`) centred on the window, then the search field, the Activity button (`MacActivityButton`) and the avatar (`MacAvatarButton`) at the end. The window's traffic lights sit at its start. The title bar never shows Back: the Library's heading holds it (`MacLibraryHeading`).

| Prop | What it does |
|---|---|
| `section` | Library or Import, the section showing. |
| `search`, `searchFocused` | What the person typed in the search field, and whether the field has focus. |
| `sync` | The Activity button's state: moving, attention or paused. |
| `avatar`, `avatarImage` | The person's name and picture. |

The title bar keeps the section tabs centred and narrows the search field where the window is short of room. The narrowed field leaves room for the Activity button, so it keeps its width as the button comes and goes.

**In the code:** macOS: `MacTitleBar` (`apps/bae-macos/bae/Modules/bae/MacTitleBar.swift`, and `apps/bae-macos/bae/TestModules/baeShots/Components/MacTitleBar.swift` for the shots).
