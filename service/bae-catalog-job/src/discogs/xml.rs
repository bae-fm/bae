//! A dump's XML, which is one long list of elements of one name.

use crate::BuildError;
use quick_xml::events::{BytesStart, Event};
use quick_xml::{Reader, XmlVersion};
use std::io::Read;

/// The bytes of elements handed over together.
const BATCH: usize = 16 << 20;

/// One element and what it holds.
#[derive(Default)]
pub(super) struct Element {
    name: Box<str>,
    attributes: Vec<(Box<str>, String)>,
    text: String,
    children: Vec<Element>,
}

fn malformed(why: impl std::fmt::Display) -> BuildError {
    BuildError::Malformed(format!("the dump's XML: {why}"))
}

fn opened(start: &BytesStart<'_>) -> Result<Element, BuildError> {
    let attributes = start
        .attributes()
        .map(|attribute| {
            let attribute = attribute.map_err(malformed)?;
            let value = attribute.normalized_value(XmlVersion::Implicit1_0).map_err(malformed)?;
            Ok((attribute.key.as_ref().into(), value.into_owned()))
        })
        .collect::<Result<_, BuildError>>()?;
    Ok(Element { name: start.name().as_ref().into(), attributes, ..Element::default() })
}

impl Element {
    /// The element that `xml` is.
    pub(super) fn parse(xml: &str) -> Result<Self, BuildError> {
        let mut reader = Reader::from_str(xml);
        // The elements open around the one being read, the outermost first.
        let mut open = vec![Element::default()];
        loop {
            let event = reader.read_event().map_err(malformed)?;
            if let Event::Start(start) = &event {
                open.push(opened(start)?);
                continue;
            }
            let Some(current) = open.last_mut() else {
                return Err(malformed("an element is closed twice"));
            };
            match event {
                Event::Empty(start) => current.children.push(opened(&start)?),
                Event::Text(text) => current.text.push_str(&text.xml10_content()),
                Event::CData(text) => current.text.push_str(&text.xml10_content()),
                Event::GeneralRef(reference) => {
                    match reference.resolve_char_ref().map_err(malformed)? {
                        Some(character) => current.text.push(character),
                        None => current.text.push_str(
                            quick_xml::escape::resolve_predefined_entity(&reference).ok_or_else(
                                || malformed(format!("the unknown entity {}", &*reference)),
                            )?,
                        ),
                    }
                }
                Event::End(_) => {
                    let closed = open.pop().unwrap_or_default();
                    match open.last_mut() {
                        Some(parent) => parent.children.push(closed),
                        None => return Err(malformed("an element is closed twice")),
                    }
                }
                Event::Eof => break,
                Event::Start(_)
                | Event::Comment(_)
                | Event::Decl(_)
                | Event::PI(_)
                | Event::DocType(_) => {}
            }
        }
        match (open.pop(), open.is_empty()) {
            (Some(mut root), true) if root.children.len() == 1 => Ok(root.children.remove(0)),
            _ => Err(malformed("an element doesn't end")),
        }
    }

    /// The attribute `name`, empty where the element has none.
    pub(super) fn attribute(&self, name: &str) -> &str {
        self.attributes.iter().find(|(had, _)| &**had == name).map_or("", |(_, value)| value)
    }

    pub(super) fn child(&self, name: &str) -> Option<&Element> {
        self.children.iter().find(|child| &*child.name == name)
    }

    /// The elements in the child `name`: a list of the dump, which is left out
    /// where it has nothing.
    pub(super) fn list(&self, name: &str) -> &[Element] {
        self.child(name).map_or(&[], |list| &list.children)
    }

    /// The text of the child `name`, empty where the element has none.
    pub(super) fn text_of(&self, name: &str) -> &str {
        self.child(name).map_or("", |child| &child.text)
    }

    pub(super) fn text(&self) -> &str {
        &self.text
    }
}

/// Give the XML of each `tag` element of `dump` to `each`, in batches.
pub(super) fn elements(
    mut dump: impl Read,
    tag: &str,
    mut each: impl FnMut(Vec<String>) -> Result<(), BuildError>,
) -> Result<(), BuildError> {
    let (open, open_with, close) = (format!("<{tag}>"), format!("<{tag} "), format!("</{tag}>"));
    let open = memchr::memmem::Finder::new(&open);
    let open_with = memchr::memmem::Finder::new(&open_with);
    let closing = memchr::memmem::Finder::new(&close);
    let mut buffer: Vec<u8> = Vec::new();
    let mut chunk = vec![0; 8 << 20];
    let mut batch = Vec::new();
    let mut size = 0;
    loop {
        let length = dump.read(&mut chunk).map_err(BuildError::Dump)?;
        if length == 0 {
            break;
        }
        // Where an end tag can start that the last read didn't finish.
        let mut look = buffer.len().saturating_sub(close.len());
        buffer.extend_from_slice(&chunk[..length]);
        let mut taken = 0;
        while let Some(found) = closing.find(&buffer[look..]) {
            let end = look + found + close.len();
            let piece = &buffer[taken..end];
            let start = [open.find(piece), open_with.find(piece)]
                .into_iter()
                .flatten()
                .min()
                .ok_or_else(|| malformed(format!("a {close} has no start")))?;
            let element = std::str::from_utf8(&piece[start..]).map_err(malformed)?;
            batch.push(element.to_string());
            size += element.len();
            (taken, look) = (end, end);
            if size >= BATCH {
                each(std::mem::take(&mut batch))?;
                size = 0;
            }
        }
        buffer.drain(..taken);
    }
    // What follows the last element is the list's own end, and a list of none
    // is its two tags.
    let rest = std::str::from_utf8(&buffer).map_err(malformed)?;
    let rest: String = rest.split_whitespace().collect();
    if rest != format!("</{tag}s>") && rest != format!("<{tag}s></{tag}s>") {
        return Err(malformed(format!("it doesn't end with </{tag}s>")));
    }
    match batch.is_empty() {
        true => Ok(()),
        false => each(batch),
    }
}
