bae is a music library app for macOS, Android, iOS, Windows and Linux. Its screens are quiet: dark surfaces in a chosen tone, one accent color, native controls, few words.

Everything here is drawn at each platform's regular size, the one the apps use by default. Other sizes, such as macOS's small and large controls, are variants to add later.

## Design terms

This README uses the design words that `builds help workflow` defines in DESIGN TERMS: board, shared board, canvas, design system, token, component, preview, design change, shot and app work. Read that section for what each word means.

## Guidelines

The design guidelines are review rules in agent-instructions, under
`projects/bae-rules/screen-content/`, so `builds review` checks every board and
screen against them. Each line names one rule file there.

- `build-each-screen-to-match-its-board.md`: every board draws the app as it
  should be, and the app changes to match it.
- `screen-words-say-only-what-the-ui-cannot.md`: sentence case, few words,
  periods, cut text, button verbs, placeholders.
- `storage-and-pinning-words.md`: the cloud, cloud home, pinning, moving to
  This Mac, waiting states.
- `notices-say-what-happened-and-the-fix.md`: what a notice says, Details,
  quiet notices, failed views.
- `colours-and-type-come-from-the-design-system.md`: tones, accents, colour
  names, status words, text styles.
- `one-primary-action-per-screen.md`: the primary button, colour in a row of
  buttons, Cancel.
- `each-platform-draws-with-its-own-parts.md`: per-platform components, settings
  layouts, spinners, empty lists.
- `dialogs-sheets-and-popovers-by-what-they-ask.md`: alerts, sheets, popovers
  and the three ways to fold things away.
- `text-in-a-block-shares-one-left-edge.md`: one left edge, markers hanging in
  the margin, leading columns.
- `menus-size-to-their-items.md`: a menu's width and its separator lines.
- `add-controls-say-add.md`: the words on a control that adds to a list.
- `page-headers-follow-the-album-page.md`: the header of a page about one
  thing.
- `board-sample-data-agrees-with-itself.md`: counts, totals and names that
  agree.
- `component-previews-hold-their-content-still.md`: a preview's named rows.
- `icons-and-status-glyphs.md`: Material Symbols, SF Symbols, the status ring.
- `no-restyling-a-component-from-outside.md`, `no-music-note-imagery.md` and
  `no-real-artist-album-song-names-in-artifacts.md`.
- In `rules/screen-content/`: `icons-only-where-they-help.md`, `no-emoji.md` and
  `no-llm-slop-chips.md`.

## Shots

The code is checked against this system in two kinds of shot. A component's code view has the component's name (`MacRow` and `IosRow` in Swift, `AndroidRow` in Kotlin) and takes values as the component takes props. Each named row of its `preview.html` (`W('Nested, off', …)`) is a state; its shot is `<platform>.component.<thing>.<state>`: the platform, the name after the platform in lower-case words joined by `-`, and the row's name the same way (`mac.component.row.nested-off`). A row's name is its state's id: renaming a row retires its shot. Screens are checked as the canvas's boards draw them (`design/mocks`).

## Using this system

Select Windows and Linux in a shared component preview to see its GPUI form. The desktop forms use the same row names.

The website (bae.fm, `website/`) draws in these tokens too: theme-gen's web target writes them as the same custom properties `tokens.css` holds, and the site's npm scripts run it before Astro (`notes/appearance.md`).

Load `tokens.css`, then `components/bundle.css`, then `components/bundle.js`, which sets `window.Bae` and needs React 18 on the page. `build-bundle.py` builds `bundle.js` and `bundle.css` from their sources in `components/src/`: `shared/` holds what every platform uses, and `mac/`, `android/` and `ios/` each hold that platform's components, one `.js` and one `.css` per area. `gpui/` holds the Windows and Linux app's components, which `gpui/99-export.js` makes from the Mac components' factories (`desktopControls` and the others) with the Windows and Linux settings, and its CSS changes only what Windows and Linux draw differently. Edit the sources, not the bundles. Each folder under `components/` is one component, with its README and its preview. `bundle.css` imports Roboto from Google Fonts, so every Android preview and board draws its text in it. Android previews and boards draw codes and paths in Droid Sans Mono, Android's monospaced face. `build-bundle.py` embeds the font from `assets/Fonts/DroidSansMono.ttf` in `bundle.css`. Windows and Linux previews and boards draw their text in Inter, which the app bundles, and `build-bundle.py` embeds it and its italic from `assets/Fonts/InterVariable.ttf` and `assets/Fonts/InterVariable-Italic.ttf` the same way. They draw each glyph as a Material Symbol at `icon-gpui-scale` times the Mac glyph's size, because Apple licenses SF Symbols for Apple platforms only. Where Roboto has no glyph for a character, as for the record links' ↗ or the keyboard's ⌫, Android draws the character from its Noto Sans Symbols, and `bundle.css` holds those glyphs as Android ships them. The Roboto of Google Fonts also lacks the non-breaking hyphen that Android's Roboto has, so `bundle.css` holds Android's glyph for it, in the family `Android Roboto`. A board draws with these fonts and no other: a character that none of them has fails the drawing, so add its glyph to the design system. On a Design canvas, mount components as `<x-import component-from-global-scope="Bae.MacButton" kind="primary">Set up</x-import>`; content inside becomes children, so a `Bae.MacBox` holds `Bae.MacRow`s and a `Bae.MacSheet` holds its content and a `Bae.MacSheetFooter`.

`groups.json` lists every component in sections: Shared, for what every platform draws the same way, then one section per platform. Each section has a one-line introduction and its groups, by what the components are for, each with an introduction, the components it holds and its subgroups, each with an introduction and components of its own. The dashboard's Design system tab draws the components in that order, under those introductions. The first line of each component's preview names the component's section and group (`<!-- @dsCard section="macOS" group="Fields" height=N -->`), and `build-bundle.py` stops with an error when they differ from the component's section and group in `groups.json`, or when `groups.json` leaves a component out.

`colors.json` puts every color of `tokens.json` in one group by its role: surfaces, text, the chosen accent, the accents a person can choose, status, lines and overlays, and colors on fills. Each group has a one-line introduction and its swatches, as clusters of colors that belong together or as a table, such as one row per accent and one column per role. A cluster, or a table column, marked `text` draws its swatches as words in the color. `ground` names the color that every swatch is laid over, so a see-through color shows as it does on screen. Each group names a scene, `colors/<scene>.html`: a small drawing in the tokens, in which each element that carries `data-color="<color>"` gets a swatch chip with a line pointing at it (`data-point="below"` points under a word instead of at its left edge). A scene draws a component of this system with an element that names it and gives its props as JSON (`data-component="Bae.StatusGlyph" data-props='{"tone": "danger"}'`), so a glyph or the drawn word in a scene is the component itself. The groups also hold the tones and the accents a person can choose, each as a table with one row per tone or accent. Such a table names a switch (its `switch`): each column names the color its cell takes the place of when the person picks the row (`sets`), and `derived` names the colors that follow a set color, at an opacity or in some themes only, such as `accent-tint`. In `tokens.json`, the colors a table sets hold one row's values, the standard ones the boards draw, and the dashboard presses that row's button first. `comparison` names a scene that the dashboard draws once for each option of one switch, above the groups, with its own switches for the other switches and the mode. The dashboard's Design system tab draws the comparison, then one switch for each table that names one and one for the mode, then each group's swatches and its scene. The switches redraw every group and scene in the tone, accent and mode they pick. The tab shows a problem in a group's place when a color is in no group, in two, or is no color of `tokens.json`.

The canvas draws each `x-import` as the component inside a `<div class="sc-host-x" style="display:contents">`; a preview page draws it bare. Both must draw the same. So a component that reads the components inside it (their type or props) reads `inner(child)` and puts a changed one back with `rewrap(child, changed)` (`src/shared/00-base.js`), and a rule in `bundle.css` that relates two components (`>`, `+`, `:first-child`, `:has(+ …)`) also names the wrapper: `.a > .b, .a > .sc-host-x > .b`. A board drawn with and without the wrapper must place every element the same.
