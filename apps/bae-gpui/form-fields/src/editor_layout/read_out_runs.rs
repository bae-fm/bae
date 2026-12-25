//! What a screen reader reads of a field's text by range, as AccessKit takes it: runs of
//! characters in reading order, and the caret and the selection as places in them. A selection
//! that a screen reader asks for names such places too.

use std::{cell::OnceCell, cmp::Ordering, ops::Range};

use gpui::{
    accesskit::{Node, NodeId, Rect, Role, TextDirection, TextPosition, TextSelection},
    A11ySubtreeBuilder, Pixels,
};
use unicode_segmentation::UnicodeSegmentation;

use super::{EditorLayout, Row, RowContent};
use crate::{
    chip_lines::Placed,
    field_line::Places,
    pin_cells,
    text_buffer::{Caret, InputKind, Selection},
    GpuiToken, TextEditor,
};

/// AccessKit counts a run's characters in a `u8` where it finds word starts.
const RUN_CHARACTERS: usize = u8::MAX as usize;
/// AccessKit states each character's length in bytes in a `u8`.
const CHARACTER_BYTES: usize = u8::MAX as usize;

pub(crate) struct ReadOutRuns {
    /// The text that the field showed.
    text: String,
    runs: Vec<Run>,
    /// Each run's node ID, once [`Self::add_to`] has given them.
    ids: OnceCell<Vec<NodeId>>,
    anchor: Place,
    focus: Place,
}

struct Run {
    /// The row that shows the run.
    row: usize,
    /// The caret at the end of that row.
    row_end: Caret,
    node: Node,
    /// The first offset of the editor's text whose caret is read in the run.
    from: usize,
    /// The stretch of the editor's text that each character stands for.
    stands_for: Vec<Range<usize>>,
}

/// A run and a character index in it.
#[derive(Clone, Copy)]
struct Place {
    run: usize,
    character: usize,
}

/// One character as AccessKit counts them: a grapheme of what the field shows, or a password's
/// dot.
struct Character<'a> {
    /// Where the caret is before it, in the editor's text. Each character of a chip's name is
    /// where the chip is.
    at: usize,
    /// The chip or the grapheme that it is all or a part of.
    stands_for: Range<usize>,
    text: &'a str,
    /// Its edges across its row.
    left: Pixels,
    right: Pixels,
    /// The bidi level it shows at. An odd level reads from right to left.
    level: u8,
    starts_word: bool,
}

/// What one or more runs read: a row, or one chip or stretch of typed text of a field with
/// chips. Each run reads characters of one level.
struct Stretch<'a> {
    /// The first offset of the editor's text whose caret is read in these runs.
    from: usize,
    /// Where the chip ends that these runs read.
    chip_end: Option<usize>,
    characters: Vec<Character<'a>>,
}

impl ReadOutRuns {
    /// Adds each run's node below the field's node, and states the caret and the selection on
    /// the field's node.
    pub(crate) fn add_to(&self, builder: &mut A11ySubtreeBuilder) {
        let ids = self.ids.get_or_init(|| {
            (0..self.runs.len()).map(|index| builder.synthetic_node_id(index)).collect()
        });
        for (index, run) in self.runs.iter().enumerate() {
            let mut node = run.node.clone();
            let in_row = |other: usize| self.runs.get(other).is_some_and(|of| of.row == run.row);
            if index.checked_sub(1).is_some_and(in_row) {
                node.set_previous_on_line(ids[index - 1]);
            }
            if in_row(index + 1) {
                node.set_next_on_line(ids[index + 1]);
            }
            builder.push_child(ids[index], node);
        }
        let position =
            |place: Place| TextPosition { node: ids[place.run], character_index: place.character };
        builder.parent_node().set_text_selection(TextSelection {
            anchor: position(self.anchor),
            focus: position(self.focus),
        });
    }

    /// The selection of the editor's text that `asked` names in these runs. None when `text`,
    /// which the field shows now, is not the text of the runs, or when `asked` names a place
    /// that they don't have.
    pub(crate) fn selection(&self, asked: &TextSelection, text: &str) -> Option<Selection> {
        if self.text != text {
            return None;
        }
        let anchor = self.place(asked.anchor)?;
        let head = self.place(asked.focus)?;
        let order = (anchor.run, anchor.character).cmp(&(head.run, head.character));
        let (from, to) = match order {
            Ordering::Less => (self.start_at(anchor), self.end_at(head)),
            Ordering::Equal => (self.caret_at(anchor), self.caret_at(head)),
            Ordering::Greater => (self.end_at(anchor), self.start_at(head)),
        };
        // Where a row wraps, the caret is on the line that `asked` names it on.
        let row_end = self.runs[head.run].row_end;
        let caret = if row_end.offset == to { row_end } else { Caret::downstream(to) };
        Some(Selection { anchor: from, head: caret })
    }

    /// The run and character that `position` names, when these runs have them.
    fn place(&self, position: TextPosition) -> Option<Place> {
        let run = self.ids.get()?.iter().position(|id| *id == position.node)?;
        let character = position.character_index;
        (character <= self.runs[run].stands_for.len()).then_some(Place { run, character })
    }

    /// Where a range that starts at `place` starts.
    fn start_at(&self, place: Place) -> usize {
        match self.runs[place.run].stands_for.get(place.character) {
            Some(stretch) => stretch.start,
            None => self.end_at(place),
        }
    }

    /// Where a range that ends at `place` ends.
    fn end_at(&self, place: Place) -> usize {
        let run = &self.runs[place.run];
        match place.character.checked_sub(1) {
            Some(before) => run.stands_for[before].end,
            None => run.from,
        }
    }

    /// Where a caret at `place` goes. A place inside a chip's name, or inside a grapheme that
    /// was cut, goes to the nearer side.
    fn caret_at(&self, place: Place) -> usize {
        let characters = &self.runs[place.run].stands_for;
        let Some(stretch) = characters.get(place.character) else {
            return self.end_at(place);
        };
        let same = |other: &&Range<usize>| *other == stretch;
        let before = characters[..place.character].iter().rev().take_while(same).count();
        let after = characters[place.character..].iter().take_while(same).count();
        if before <= after {
            stretch.start
        } else {
            stretch.end
        }
    }
}

impl EditorLayout {
    /// The runs of the text that the field shows, with their places at `scale`.
    pub(crate) fn read_out_runs(&self, editor: &TextEditor, scale: f32) -> ReadOutRuns {
        let text = editor.display_text();
        let secret = editor.kind() == InputKind::Secret;
        // A password's words are not read out.
        let words = if secret { Vec::new() } else { word_starts(text) };
        let mut runs = Vec::new();
        // Each run's first offset, and where each of its characters is in the editor's text.
        let mut offsets: Vec<(usize, Vec<usize>)> = Vec::new();
        for (index, row) in self.rows.iter().enumerate() {
            let row_end = self.caret_on(index, row.end);
            for stretch in self.stretches(row, text, secret, &words) {
                let mut chunks = stretch
                    .characters
                    .chunk_by(|before, after| before.level == after.level)
                    .flat_map(|level| level.chunks(RUN_CHARACTERS))
                    .collect::<Vec<_>>();
                if chunks.is_empty() {
                    chunks.push(&[]);
                }
                for (chunk_index, chunk) in chunks.into_iter().enumerate() {
                    let from = if chunk_index == 0 {
                        stretch.from
                    } else {
                        // A chip is one place of the text: a caret after it is at the end of
                        // its last run.
                        stretch.chip_end.unwrap_or_else(|| chunk[0].at)
                    };
                    offsets.push((from, chunk.iter().map(|character| character.at).collect()));
                    runs.push(Run {
                        row: index,
                        row_end,
                        node: self.run_node(index, chunk, scale),
                        from,
                        stands_for: chunk
                            .iter()
                            .map(|character| character.stands_for.clone())
                            .collect(),
                    });
                }
            }
        }
        let place = |caret: Caret| {
            // An upstream caret is read after the upper row's characters.
            let (row, _) = self.row_at(caret);
            let shown = runs.partition_point(|run| run.row <= row);
            let run = offsets[..shown]
                .partition_point(|(from, _)| *from <= caret.offset)
                .saturating_sub(1);
            let character = offsets[run].1.partition_point(|at| *at < caret.offset);
            Place { run, character }
        };
        let selection = editor.selection();
        let anchor = place(selection.caret_before(selection.anchor));
        ReadOutRuns {
            text: text.to_owned(),
            ids: OnceCell::new(),
            anchor,
            focus: place(selection.head),
            runs,
        }
    }

    /// What `row` reads, in order.
    fn stretches<'a>(
        &self,
        row: &'a Row,
        text: &'a str,
        secret: bool,
        words: &[usize],
    ) -> Vec<Stretch<'a>> {
        let letters = row.places.in_text_order();
        // The characters of the typed text from `start` to `end`.
        let typed = |start: usize, end: usize| {
            let characters = characters(&text[start..end])
                .into_iter()
                .enumerate()
                .map(|(index, (offset, character, grapheme))| {
                    let at = start + offset;
                    let (mut left, mut right, level) = match letters.covering(at) {
                        Some((letter, left, right)) if at < row.shown => {
                            (left, right, letter.level)
                        }
                        // A cut value shows no letter for the character.
                        _ => {
                            let after = row.x_for(row.shown);
                            (after, after, row.places.order.level())
                        }
                    };
                    if let Some(pin) = self.pin {
                        left = pin.box_left(index);
                        right = left + pin_cells::CELL_WIDTH;
                    }
                    let starts_word = words.binary_search(&at).is_ok();
                    let text = if secret { "•" } else { character };
                    let stands_for = start + grapheme.start..start + grapheme.end;
                    Character { at, stands_for, text, left, right, level, starts_word }
                })
                .collect();
            Stretch { from: start, chip_end: None, characters }
        };
        match &row.content {
            RowContent::Chips { placed, .. } if !placed.is_empty() => placed
                .iter()
                .map(|part| match part.token() {
                    Some(token) => chip(part, token),
                    None => typed(part.start, part.end),
                })
                .collect(),
            _ => vec![typed(row.start, row.end)],
        }
    }

    /// The node of one run of the row at `row`.
    fn run_node(&self, row: usize, characters: &[Character], scale: f32) -> Node {
        // A run without characters is the caret of an empty field or PIN.
        let caret = || match self.pin {
            Some(pin) => pin.box_left(0),
            None => self.rows[row].x_for(self.rows[row].start),
        };
        let lefts = characters.iter().map(|character| character.left);
        let left = lefts.reduce(Pixels::min).unwrap_or_else(caret);
        let rights = characters.iter().map(|character| character.right);
        let right = rights.reduce(Pixels::max).unwrap_or_else(caret);
        let right_to_left = characters.first().is_some_and(|character| character.level % 2 == 1);
        let (origin, height) = match self.pin {
            Some(_) => (self.bounds.origin, pin_cells::CELL_HEIGHT),
            None => (self.origin(row), self.height),
        };
        let device = |pixels: Pixels| f32::from(pixels) * scale;
        let mut node = Node::new(Role::TextRun);
        node.set_value(characters.iter().map(|character| character.text).collect::<String>());
        node.set_character_lengths(
            characters
                .iter()
                .map(|character| {
                    u8::try_from(character.text.len()).expect("a character was cut to fit")
                })
                .collect::<Vec<_>>(),
        );
        node.set_word_starts(
            characters
                .iter()
                .enumerate()
                .filter(|(_, character)| character.starts_word)
                .map(|(index, _)| u8::try_from(index).expect("a run was cut to fit"))
                .collect::<Vec<_>>(),
        );
        // AccessKit counts each character's place from the side where the run starts.
        node.set_character_positions(
            characters
                .iter()
                .map(|character| {
                    device(if right_to_left {
                        right - character.right
                    } else {
                        character.left - left
                    })
                })
                .collect::<Vec<_>>(),
        );
        node.set_character_widths(
            characters
                .iter()
                .map(|character| device(character.right - character.left))
                .collect::<Vec<_>>(),
        );
        node.set_text_direction(if right_to_left {
            TextDirection::RightToLeft
        } else {
            TextDirection::LeftToRight
        });
        node.set_bounds(Rect {
            x0: device(origin.x + left).into(),
            y0: device(origin.y).into(),
            x1: device(origin.x + right).into(),
            y1: device(origin.y + height).into(),
        });
        node
    }
}

/// A chip, which reads as its value's name.
fn chip<'a>(part: &Placed, token: &'a GpuiToken) -> Stretch<'a> {
    let places: Places = token.name_places();
    let letters = places.in_text_order();
    let characters = characters(token.name())
        .into_iter()
        .map(|(offset, character, _)| {
            let (letter, left, right) =
                letters.covering(offset).expect("a chip's name has a letter at each character");
            Character {
                at: part.start,
                stands_for: part.start..part.end,
                text: character,
                left: part.x + left,
                right: part.x + right,
                level: letter.level,
                starts_word: offset == 0,
            }
        })
        .collect();
    Stretch { from: part.start, chip_end: Some(part.end), characters }
}

/// Where each word of `text` starts. The spaces after a word are a part of it, and punctuation
/// is a word of its own. The character that stands for a chip is a word of its own too.
fn word_starts(text: &str) -> Vec<usize> {
    text.split_word_bound_indices()
        .filter(|(_, segment)| !segment.chars().all(char::is_whitespace))
        .map(|(at, _)| at)
        .collect()
}

/// The graphemes of `text`, where each starts and the whole grapheme that it is of. A grapheme
/// that is longer than a character can be is cut between code points.
fn characters(text: &str) -> Vec<(usize, &str, Range<usize>)> {
    let mut characters = Vec::new();
    for (mut at, mut grapheme) in text.grapheme_indices(true) {
        let whole = at..at + grapheme.len();
        while grapheme.len() > CHARACTER_BYTES {
            let cut = (1..=CHARACTER_BYTES)
                .rev()
                .find(|&cut| grapheme.is_char_boundary(cut))
                .expect("a code point is at most 4 bytes");
            characters.push((at, &grapheme[..cut], whole.clone()));
            at += cut;
            grapheme = &grapheme[cut..];
        }
        characters.push((at, grapheme, whole));
    }
    characters
}
