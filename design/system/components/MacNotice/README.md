# MacNotice

macOS's notice: a tinted box in its tone, the tone's glyph at the top left. It says something about part of a screen: an error, a warning, information, a success. A title says it; a subtitle, when there is one, says what to do, and then the title is bold. When there is an error behind it, the notice's secondary button is Details, which opens `MacAlert` with `details`, with the explanation and the causes. A view that failed whole is a notice too, in the centred layout.

| Prop | |
| --- | --- |
| `tone` | `info`, `success`, `warning`, `danger` or `neutral` (the default, with no glyph). |
| `title` | What happened. |
| `subtitle` | What to do about it. |
| `action` | The label of the notice's own button (Retry, Open settings): a secondary button, tinted on a filled notice, last in the row. |
| `quiet` | Drawn as a row: no fill, the screen's text. For a list of problems, such as the Activity panel's Needs attention. Also inside an alert or dialog, always: a filled box there stands out from everything else in it.|
| `secondary` | Details, a borderless button in the accent that opens the error's causes in a popup. It comes first, before the action. Centred on the stage, it takes the stage's secondary text, as Retry's label does. |
| `leave` | Centred only: the label of a button that leaves the screen the notice fills (Cancel), first in the row, where the notice is the screen's only way back: a failed Reset from cloud. |
| `layout` | `paragraph` (the default) or `centered`: in the middle of the space it's given, the glyph (an outline, in grey) in front of the title, the title in secondary text when it stands alone and in primary over a subtitle, the button's label in secondary text and Details in the accent, centred under it. For a view that failed whole (the album grid, the import list, a composer's page, the lightbox's image), or a part of one (the rest of the queue). |
| `buttons` | Where the buttons go in the paragraph layout: `inline` (the default), on the text's line at the right, centred on it, the text wrapping beside them; or `below`, on a line of their own under the text, in line with it, for a long button in a narrow place (the Activity panel's Open Sync Settings). The centred layout always puts them in one row under the title. |
| `dismiss` | A dim × at the right, level with the title: takes the notice away without fixing what it reports. For the Activity panel's problems, each of which still shows where it's fixed (such as Settings → Sync). |
| `opens` | A click on the row opens the error's details, so the title is the button that opens them and the notice has no Details button. For a list of problems, such as the Activity panel's Needs attention. |
| `icon` | On unless `false`. |
| `stage` | Centred only: on the lightbox's dark stage, in the stage's text colours; its buttons take `MacButton`'s `stage`, so Retry's fill reads on the stage in both modes. |
| children | Other content, in place of or after the title. |

Inside a `MacBox` a filled notice keeps to the rows' edges: it is inset by the rows' padding, never out to the box's sides.

Its text takes the size of the screen it sits in. The glyph is 1.19 times the text, centred on the first line. In light, success, warning and danger fill with their own pale notice colour (`success-notice` …), info fills with the accent's tint (`accent-tint`), and each takes `on-notice` text. In dark, every notice has the neutral fill and the screen's text, and only the glyph carries the tone: a coloured fill over a dark screen reads grey or brown when see-through and glares when solid.

Its text buttons (Details) are the accent, so they read apart from the title. Every notice's glyph is the status glyph, a ring with its mark, in the tone's colour (grey in the centred layout): a filled disc is louder than the words beside it.

**In the code:** macOS: BaeKit's `MacNotice` (`apps/BaeKit/Sources/BaeKitViews/MacNotice.swift`), whose Details button opens an alert and whose centred look draws a view that failed whole.
