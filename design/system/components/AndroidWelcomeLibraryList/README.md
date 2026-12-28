# AndroidWelcomeLibraryList

The libraries on this device, as the welcome screen lists them: a row for each library with its ⋯ menu, and Add library as the card's last row.

| Prop | |
| --- | --- |
| `state` | `''` (the default), `removing`, `unreadable` or `damaged-join`, as `MacWelcomeLibraryList` draws them. |

While a library is removed, its row shows the removal's step, such as Leaving the library…, as the row's second line in secondary text, with a ring where the ⋮ was, which fills with what the step counts and turns its arc while it counts nothing.

**In the code:** Android: `AndroidWelcomeLibraryList` (`apps/bae-android/app/src/main/java/fm/bae/app/ui/welcome/AndroidWelcomeLibraryList.kt`).
