# Logos

`bae-sheep.svg` is the sheep from `icon-source.svg` at the repository's root, the one copy to edit. The drawing uses fills and strokes without clip paths. The sheep has no background. On an app icon it sits on a pale pink tile, `#FFD6E7`.

`bae-favicon-16.svg` and `bae-favicon-32.svg` are the sheep drawn pixel by pixel for favicons and icons at those sizes. They are their own drawings, not scaled copies, so a change to the sheep is redrawn here by hand. The website's `public/` folder symlinks both, and every page of bae.fm uses them as its favicons.

`bae-word.svg` is "bae" in Fredoka SemiBold, turned into a drawing. It's white here; `Logo` uses it as a mask, so it takes the text colour around it.

`forms.json` holds how the logo's pair (the sheep over the word) and its inline form (the sheep before the word) lay the word out: the word's width and the gap between the sheep and the word, each a fraction of the sheep's width. The design system's `Logo` and the website's logo both read it, and each takes the word's and the sheep's proportions from their drawings' `viewBox`.

The Mac and iPhone apps use BaeKit's shared `Resources/Logo.xcassets` catalog. Its two image sets link to `icon-source.svg` at the repository root and `bae-word.svg` in this folder. The Android build converts both drawings to vector drawables.
