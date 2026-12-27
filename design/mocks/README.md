# Mocks

bae's screens as they should work. Each `.dc.html` file is one board, in the
format of a claude.ai Design canvas, named for its board:
`<platform>.<area>.<screen>[.<state>]` (`mac.settings.subsonic.port-in-use`);
`canvas.json` places the boards on pages and holds the notes beside them.
A board draws each piece of its screen with the design system's component
for it (`x-import`), and no board mounts another board. A board that every
platform shares, such as a table of states, takes `all` as its platform
(`all.settings.sync.states-table`).

`shots.txt` lists, one name a line, the boards whose screens get a shot: the
app's real view drawn in a test and checked against the board. Proposals,
boards that gather every state of a component side by side and the Mac boards
of a panel that macOS draws, such as the album's Save As, have none; a board
for a screen the code doesn't build yet joins the list when it does.

`runtime.toml` records the canvas runtime the boards are drawn with (the
sha256 of a canvas's `artifact-type/dc-runtime.js`), so the shot check draws
boards with that one.

Yellow notes beside a row name what the code needs.

Boards mount the design system in `../system/` under the address `ds/bae/`,
where the program that draws a board serves it.
