use std::{
    collections::{BTreeMap, BTreeSet},
    io,
};

#[derive(Clone, Copy)]
pub struct Scene<C> {
    pub name: &'static str,
    pub draw: C,
}

#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize)]
pub struct BoardSize {
    pub width: f32,
    pub height: f32,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Shard {
    index: usize,
    count: usize,
}

impl Shard {
    pub fn new(index: usize, count: usize) -> gpui::Result<Self> {
        if index >= count {
            return Err(invalid(format!("Invalid shot shard {index} of {count}")).into());
        }
        Ok(Self { index, count })
    }
}

pub struct CapturePlan<C>(Vec<(Scene<C>, BoardSize)>);

impl<C: Copy> CapturePlan<C> {
    pub fn new(
        scenes: &[Scene<C>],
        selection: &str,
        board_sizes: &str,
        shard: Shard,
    ) -> gpui::Result<Self> {
        let sizes = parse_sizes(board_sizes)?;
        let mut names = BTreeSet::new();
        for scene in scenes {
            if !names.insert(scene.name) {
                return Err(invalid(format!("Duplicate shot {}", scene.name)).into());
            }
        }
        let mut selected = BTreeMap::new();
        for selector in selection.split(':') {
            let mut matched = false;
            for scene in scenes {
                let matches = match selector.strip_prefix('=') {
                    Some(exact) => scene.name == exact,
                    // A prefix that ends in a dot takes the scene it names too.
                    None => {
                        !selector.is_empty()
                            && (scene.name.starts_with(selector)
                                || selector.strip_suffix('.') == Some(scene.name))
                    }
                };
                if matches {
                    let size = sizes
                        .get(scene.name)
                        .ok_or_else(|| invalid(format!("Missing board size for {}", scene.name)))?;
                    selected.insert(scene.name, (*scene, *size));
                    matched = true;
                }
            }
            if !matched {
                return Err(invalid(format!("Shot selection {selector:?} matches no scene")).into());
            }
        }

        Ok(Self(selected.into_values().skip(shard.index).step_by(shard.count).collect()))
    }

    /// Whether this shard has no scene to take.
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn scenes(self) -> impl Iterator<Item = (Scene<C>, BoardSize)> {
        self.0.into_iter()
    }
}

fn parse_sizes(input: &str) -> gpui::Result<BTreeMap<&str, BoardSize>> {
    let mut sizes = BTreeMap::new();
    for entry in input.split(';').filter(|entry| !entry.is_empty()) {
        let invalid_size = || invalid(format!("Invalid shot board size {entry:?}"));
        let (name, dimensions) = entry.split_once('@').ok_or_else(invalid_size)?;
        let (width, height) = dimensions.split_once('x').ok_or_else(invalid_size)?;
        let width: f32 = width.parse().map_err(|error| invalid(format!("{entry}: {error}")))?;
        let height: f32 = height.parse().map_err(|error| invalid(format!("{entry}: {error}")))?;
        if name.is_empty()
            || !width.is_finite()
            || !height.is_finite()
            || width <= 0.
            || height <= 0.
        {
            return Err(invalid_size().into());
        }
        if sizes.insert(name, BoardSize { width, height }).is_some() {
            return Err(invalid(format!("Duplicate shot board size for {name}")).into());
        }
    }
    Ok(sizes)
}

fn invalid(message: String) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, message)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SCENES: &[Scene<()>] = &[
        Scene { name: "gpui.component.window.window", draw: () },
        Scene { name: "gpui.component.reader.ready", draw: () },
        Scene { name: "gpui.component.reader.ready-focus", draw: () },
    ];
    const SIZES: &str = "gpui.component.window.window@480x240;gpui.component.reader.ready@128x96;gpui.component.reader.ready-focus@128x96";

    #[test]
    fn gpui_capture_shards_a_sorted_selection_and_matches_exact_names() {
        let names = |selection, index| {
            CapturePlan::new(SCENES, selection, SIZES, Shard::new(index, 2).unwrap())
                .unwrap()
                .scenes()
                .map(|(scene, _)| scene.name)
                .collect::<Vec<_>>()
        };
        assert_eq!(
            names("gpui.component.", 0),
            ["gpui.component.reader.ready", "gpui.component.window.window"]
        );
        assert_eq!(names("gpui.component.", 1), ["gpui.component.reader.ready-focus"]);
        assert_eq!(names("=gpui.component.reader.ready", 0), ["gpui.component.reader.ready"]);
        assert!(names("=gpui.component.reader.ready", 1).is_empty());
    }

    #[test]
    fn gpui_capture_takes_the_scene_a_dotted_prefix_names() {
        const SCENES: &[Scene<()>] = &[
            Scene { name: "gpui.settings.library", draw: () },
            Scene { name: "gpui.settings.library-rename", draw: () },
            Scene { name: "gpui.settings.library.empty", draw: () },
        ];
        const SIZES: &str = "gpui.settings.library@128x96;gpui.settings.library-rename@128x96;gpui.settings.library.empty@128x96";
        let names =
            CapturePlan::new(SCENES, "gpui.settings.library.", SIZES, Shard::new(0, 1).unwrap())
                .unwrap()
                .scenes()
                .map(|(scene, _)| scene.name)
                .collect::<Vec<_>>();
        assert_eq!(names, ["gpui.settings.library", "gpui.settings.library.empty"]);
    }

    #[test]
    fn gpui_capture_rejects_invalid_requests_before_sharding() {
        let shard = Shard::new(1, 2).unwrap();
        assert!(CapturePlan::new(SCENES, "not-found:gpui.component.window.", SIZES, shard).is_err());
        assert!(CapturePlan::new(SCENES, "gpui.component.", "", shard).is_err());
        assert!(
            CapturePlan::new(&[SCENES[0], SCENES[0]], "gpui.component.", SIZES, shard,).is_err()
        );
    }
}
