# IosKeyboard

The keyboard, drawn plainly: three rows of letters, the bottom row with the number key, the space bar and return, in the 328 points iOS gives it, with the suggestion bar above the letters. `plain` draws it with no suggestion bar, 302 points tall, as iOS shows it for a secure field or a field with autocorrection off. `digits` draws the number pad, 302 points tall, that a field of digits opens, such as a PIN's: three rows of three digits, then 0 with delete beside it. `IosScreen` draws the keyboard with `keyboard`, or with `keyboard: 'plain'` with no suggestion bar, and `IosLibraryScreen` with `keyboard` or `searching`.

**In the code:** iOS: the system keyboard; nothing to build.
