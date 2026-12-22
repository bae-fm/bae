# MacWelcomeHome

The welcome window's content: the logo over "Your music, everywhere", then `MacWelcomeLibraryList` and whatever follows it. MacWelcomeHome fills a `MacWelcomeWindow`.

| Prop | |
| --- | --- |
| `state` | `MacWelcomeLibraryList`'s state. |
| `empty` | This Mac has no library yet: a larger logo sits over `MacWelcomeActions`, in place of the list. |
| children | What follows the libraries, such as the restore codes that iCloud Keychain holds. |

**In the code:** macOS: `MacWelcomeHome` (`apps/bae-macos/bae/Modules/WelcomeScreen/MacWelcomeHome.swift`).
