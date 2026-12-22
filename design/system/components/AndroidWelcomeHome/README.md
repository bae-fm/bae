# AndroidWelcomeHome

The welcome screen's content: the logo over "Your music, everywhere", then `AndroidWelcomeLibraryList` and whatever follows it. AndroidWelcomeHome fills an `AndroidScreen`.

| Prop | |
| --- | --- |
| `state` | `AndroidWelcomeLibraryList`' state. |
| `empty` | This device has no library yet: a larger logo in the middle of the screen, and `AndroidWelcomeActions` at its bottom. |
| children | What follows the libraries, such as the restore codes saved on this device. Each child keeps the screen's edge margin itself, as a card does. |

**In the code:** Android: `AndroidWelcomeHome` (`apps/bae-android/app/src/main/java/fm/bae/app/ui/welcome/CodeScreen.kt`).
