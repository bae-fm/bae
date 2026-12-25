//! What a screen reader reads of a field's text by range, as AccessKit takes it: runs of
//! characters in reading order, and the caret and the selection as places in them.

use gpui::{
    accesskit::{Node, NodeId, Rect, Role, TextDirection, TextPosition, TextSelection},
    px, A11ySubtreeBuilder, Pixels,
};
use unicode_segmentation::UnicodeSegmentation;

use super::{EditorLayout, Row, RowContent};
use crate::{chip_lines::Placed, pin_cells, text_buffer::InputKind, GpuiToken, TextEditor};

/// AccessKit counts a run's characters in a `u8` where it finds word starts.
const RUN_CHARACTERS: usize = u8::MAX as usize;
/// AccessKit states each character's length in bytes in a `u8`.
const CHARACTER_BYTES: usize = u8::MAX as usize;

pub(crate) struct ReadOutRuns {
    /// Each run's node and the row that shows it.
    runs: Vec<(usize, Node)>,
    anchor: Place,
    focus: Place,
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
    text: &'a str,
    /// Its edges across its row.
    left: Pixels,
    right: Pixels,
    starts_word: bool,
}

/// What one or more runs read: a row, or one chip or stretch of typed text of a field with
/// chips.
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
        let ids = (0..self.runs.len())
            .map(|index| builder.synthetic_node_id(index))
            .collect::<Vec<NodeId>>();
        for (index, (row, node)) in self.runs.iter().enumerate() {
            let mut node = node.clone();
            let in_row = |other: usize| self.runs.get(other).is_some_and(|(of, _)| of == row);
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
            let mut stretches = self.stretches(row, text, secret, &words);
            if text.as_bytes().get(row.end) == Some(&b'\n') {
                let at = row.x_for(row.end);
                let last = stretches.last_mut().expect("a row has a stretch");
                last.characters.push(Character {
                    at: row.end,
                    text: "\n",
                    left: at,
                    right: at,
                    starts_word: false,
                });
            }
            for stretch in stretches {
                let mut chunks = stretch.characters.chunks(RUN_CHARACTERS).collect::<Vec<_>>();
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
                    runs.push((index, self.run_node(index, chunk, scale)));
                }
            }
        }
        let place = |offset: usize| {
            let run = offsets.partition_point(|(from, _)| *from <= offset).saturating_sub(1);
            let character = offsets[run].1.partition_point(|at| *at < offset);
            Place { run, character }
        };
        let selection = editor.selection();
        ReadOutRuns { anchor: place(selection.anchor), focus: place(selection.head), runs }
    }

    /// What `row` reads, in order.
    fn stretches<'a>(
        &self,
        row: &'a Row,
        text: &'a str,
        secret: bool,
        words: &[usize],
    ) -> Vec<Stretch<'a>> {
        // The characters of the typed text from `start` to `end`, whose places `x_for` gives.
        let typed = |start: usize, end: usize, x_for: &dyn Fn(usize) -> Pixels| {
            let characters = characters(&text[start..end])
                .into_iter()
                .enumerate()
                .map(|(index, (offset, character))| {
                    let at = start + offset;
                    let (left, right) = match self.pin {
                        Some(_) => {
                            let left = pin_cells::CELL_STEP * index;
                            (left, left + pin_cells::CELL_WIDTH)
                        }
                        None => (x_for(at), x_for(at + character.len())),
                    };
                    let starts_word = words.binary_search(&at).is_ok();
                    let text = if secret { "•" } else { character };
                    Character { at, text, left, right, starts_word }
                })
                .collect();
            Stretch { from: start, chip_end: None, characters }
        };
        match &row.content {
            RowContent::Chips(placed) if !placed.is_empty() => placed
                .iter()
                .map(|part| match part.token() {
                    Some(token) => chip(part, token),
                    None => typed(part.start, part.end, &|offset| part.x_for(offset)),
                })
                .collect(),
            _ => vec![typed(row.start, row.end, &|offset| row.x_for(offset))],
        }
    }

    /// The node of one run of the row at `row`.
    fn run_node(&self, row: usize, characters: &[Character], scale: f32) -> Node {
        let left = characters.first().map_or(px(0.), |character| character.left);
        let right = characters.last().map_or(px(0.), |character| character.right);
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
        node.set_character_positions(
            characters.iter().map(|character| device(character.left - left)).collect::<Vec<_>>(),
        );
        node.set_character_widths(
            characters
                .iter()
                .map(|character| device(character.right - character.left))
                .collect::<Vec<_>>(),
        );
        node.set_text_direction(TextDirection::LeftToRight);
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
    let characters = characters(token.name())
        .into_iter()
        .map(|(offset, character)| Character {
            at: part.start,
            text: character,
            left: part.x + token.name_x(offset),
            right: part.x + token.name_x(offset + character.len()),
            starts_word: offset == 0,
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

/// The graphemes of `text` and where each starts. A grapheme that is longer than a character can
/// be is cut between code points.
fn characters(text: &str) -> Vec<(usize, &str)> {
    let mut characters = Vec::new();
    for (mut at, mut grapheme) in text.grapheme_indices(true) {
        while grapheme.len() > CHARACTER_BYTES {
            let cut = (1..=CHARACTER_BYTES)
                .rev()
                .find(|&cut| grapheme.is_char_boundary(cut))
                .expect("a code point is at most 4 bytes");
            characters.push((at, &grapheme[..cut]));
            at += cut;
            grapheme = &grapheme[cut..];
        }
        characters.push((at, grapheme));
    }
    characters
}
