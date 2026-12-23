//! The theme as Rust for the Windows and Linux app.

use std::fmt::{self, Write};

use crate::{lengths, Argb, RawTokens, Roles, Theme};

/// The Rust module the GPUI app compiles.
pub const FILE: &str = "theme.rs";

#[derive(Debug, Default)]
pub(crate) struct Overrides {
    font_family: Option<String>,
    window_radius: Option<f64>,
    symbol_scale: Option<f32>,
    circle_symbol_scale: Option<f32>,
}

impl Overrides {
    pub(crate) fn read(raw: &RawTokens, problems: &mut Vec<String>) -> Self {
        let font_family = raw.text.families.get("gpui").and_then(|stack| {
            let family = stack.split(',').next()?.trim().trim_matches(['"', '\'']);
            if family.is_empty() {
                problems.push("tokens.json type.families.gpui needs a font family".into());
                return None;
            }
            Some(family.to_string())
        });
        let window_radius = ["radius-gpui-window", "radius-window"]
            .into_iter()
            .find_map(|name| raw.radius.tokens.iter().find(|token| token.name == name))
            .map(|token| lengths::shared_length(token, problems));
        let mut overrides = Self { font_family, window_radius, ..Self::default() };
        if let Some(icons) = &raw.icon_gpui {
            for token in &icons.tokens {
                let scale = match token.name.as_str() {
                    "icon-gpui-scale" => &mut overrides.symbol_scale,
                    "icon-gpui-circle-scale" => &mut overrides.circle_symbol_scale,
                    name => {
                        problems
                            .push(format!("tokens.json icon-gpui has an unknown token `{name}`."));
                        continue;
                    }
                };
                if scale.is_some() {
                    problems.push(format!("tokens.json repeats `{}`", token.name));
                }
                match token.value.parse::<f32>() {
                    Ok(value) if value.is_finite() && value > 0.0 => *scale = Some(value),
                    _ => problems.push(format!(
                        "tokens.json `{}` needs a positive scale. Got `{}`.",
                        token.name, token.value
                    )),
                }
            }
        }
        overrides
    }
}

pub fn rust(theme: &Theme) -> String {
    let mut out = String::new();
    write_rust(&mut out, theme).expect("writing to a String does not fail");
    out
}

fn write_rust(out: &mut String, theme: &Theme) -> fmt::Result {
    out.push_str(HEADER);
    choice_enum(
        out,
        "SurfaceTone",
        theme.tones.iter().map(|tone| tone.name.as_str()),
        &theme.tones[theme.standard.tone].name,
    )?;
    choice_enum(
        out,
        "AccentChoice",
        theme.accents.iter().map(|accent| accent.name.as_str()),
        &theme.accents[theme.standard.accent].name,
    )?;

    out.push_str("\n/// A tone's surfaces in one appearance.\npub struct ToneSurfaces {\n");
    for role in theme.tones[0].surfaces.light.keys() {
        writeln!(out, "    pub {}: Rgba,", snake_case(role))?;
    }
    out.push_str(
        "}\n\nimpl SurfaceTone {\n    pub fn surfaces(self, appearance: WindowAppearance) -> ToneSurfaces {\n        match (self, is_dark(appearance)) {\n",
    );
    for tone in &theme.tones {
        for (dark, roles) in [(false, &tone.surfaces.light), (true, &tone.surfaces.dark)] {
            writeln!(
                out,
                "            (Self::{}, {dark}) => ToneSurfaces {{",
                variant(&tone.name)
            )?;
            colours(out, roles, 16)?;
            out.push_str("            },\n");
        }
    }
    out.push_str("        }\n    }\n}\n");

    out.push_str(ACCENT_COLORS);
    for accent in &theme.accents {
        writeln!(out, "            Self::{} => AccentColors {{", variant(&accent.name))?;
        colours(out, &accent.roles(), 16)?;
        out.push_str("            },\n");
    }
    out.push_str("        }\n    }\n}\n");

    out.push_str(SEMANTIC_COLORS);
    for (role, light) in &theme.semantics.light {
        writeln!(
            out,
            "    pub const {}: AppearanceColor = AppearanceColor {{ light: {}, dark: {} }};",
            constant(role),
            rgba_literal(*light),
            rgba_literal(theme.semantics.dark[role]),
        )?;
    }
    out.push_str("}\n");

    out.push_str("\npub enum ThemeOpacity {}\n\nimpl ThemeOpacity {\n");
    for (role, value) in &theme.opacity {
        writeln!(out, "    pub const {}: f32 = {value:?};", constant(role))?;
    }
    out.push_str("}\n");
    let mut radius = theme.radius.clone();
    if let Some(window_radius) = theme.gpui.window_radius {
        radius.insert("window".into(), window_radius);
    }
    lengths(out, "ThemeRadius", radius.iter().map(|(role, value)| (role, *value)))?;
    lengths(out, "ThemeSpace", theme.space.iter().map(|(role, value)| (role, *value)))?;
    lengths(out, "ThemeSize", theme.size.iter().map(|(role, size)| (role, size.macos)))?;

    out.push_str(TEXT);
    for (role, text) in &theme.text {
        let Some(apple) = &text.apple else { continue };
        let family = theme.gpui.font_family.as_deref().unwrap_or(if text.monospaced {
            "SF Mono"
        } else {
            ".SystemUIFont"
        });
        let size = apple.macos;
        let line_height = apple
            .macos_line
            .map_or_else(|| "None".to_string(), |line| format!("Some(px({line:?}))"));
        let tracking = text.tracking;
        let weight = text.weight.css();
        writeln!(
            out,
            "    pub const {}: Self = Self {{\n        family: {family:?},\n        size: px({size:?}),\n        line_height: {line_height},\n        tracking: px({tracking:?}),\n        weight: FontWeight({weight}.0),\n    }};",
            constant(role),
        )?;
    }
    out.push_str("}\n");

    out.push_str(ICON);
    let symbol_scale = theme.gpui.symbol_scale.unwrap_or(1.0);
    let circle_symbol_scale = theme.gpui.circle_symbol_scale.unwrap_or(1.0);
    writeln!(out, "    const SYMBOL_SCALE: f32 = {symbol_scale:?};")?;
    writeln!(out, "    const CIRCLE_SYMBOL_SCALE: f32 = {circle_symbol_scale:?};")?;
    for (role, icon) in &theme.icon {
        let Some(apple) = &icon.apple else { continue };
        writeln!(
            out,
            "    pub const {}: Self = Self {{ size: px({:?}), weight: FontWeight({}.0) }};",
            constant(role),
            apple.macos,
            apple.weight.css(),
        )?;
    }
    out.push_str("}\n");
    Ok(())
}

fn choice_enum<'a>(
    out: &mut String,
    name: &str,
    choices: impl Iterator<Item = &'a str>,
    standard: &str,
) -> fmt::Result {
    let choices: Vec<_> = choices.map(|key| (variant(key), key)).collect();
    writeln!(out, "\n#[derive(Clone, Copy, Debug, PartialEq, Eq)]\npub enum {name} {{")?;
    for (choice, _) in &choices {
        writeln!(out, "    {choice},")?;
    }
    writeln!(
        out,
        "}}\n\nimpl {name} {{\n    pub const STANDARD: Self = Self::{};\n    pub const CHOICES: &[Self] = &[",
        variant(standard),
    )?;
    for (choice, _) in &choices {
        writeln!(out, "        Self::{choice},")?;
    }
    out.push_str("    ];\n\n    pub fn key(self) -> &'static str {\n        match self {\n");
    for (choice, key) in &choices {
        writeln!(out, "            Self::{choice} => {key:?},")?;
    }
    out.push_str(
        "        }\n    }\n\n    pub fn from_key(key: &str) -> Option<Self> {\n        Self::CHOICES.iter().copied().find(|choice| choice.key() == key)\n    }\n}\n",
    );
    Ok(())
}

fn variant(choice: &str) -> String {
    let mut name = choice.to_string();
    name[..1].make_ascii_uppercase();
    name
}

fn snake_case(role: &str) -> String {
    let mut name = String::new();
    for letter in role.chars() {
        if letter.is_ascii_uppercase() {
            name.push('_');
        }
        name.push(letter.to_ascii_lowercase());
    }
    name
}

fn constant(role: &str) -> String {
    snake_case(role).to_ascii_uppercase()
}

fn colours(out: &mut String, roles: &Roles, indent: usize) -> fmt::Result {
    let pad = " ".repeat(indent);
    for (role, color) in roles {
        writeln!(out, "{pad}{}: rgba({}),", snake_case(role), rgba_literal(*color))?;
    }
    Ok(())
}

fn rgba_literal(argb: Argb) -> String {
    let rgba = argb.0.rotate_left(8);
    format!("0x{:04x}_{:04x}", rgba >> 16, rgba & 0xffff)
}

fn lengths<'a>(
    out: &mut String,
    name: &str,
    lengths: impl Iterator<Item = (&'a String, f64)>,
) -> fmt::Result {
    writeln!(out, "\npub enum {name} {{}}\n\nimpl {name} {{")?;
    for (role, value) in lengths {
        writeln!(out, "    pub const {}: Pixels = px({value:?});", constant(role))?;
    }
    out.push_str("}\n");
    Ok(())
}

const HEADER: &str =
    "// Generated by theme-gen from design/theme.toml and design/system/tokens.json.

use gpui::{px, rgba, FontWeight, Pixels, Rgba, WindowAppearance};

fn is_dark(appearance: WindowAppearance) -> bool {
    matches!(appearance, WindowAppearance::Dark | WindowAppearance::VibrantDark)
}
";

const ACCENT_COLORS: &str = "
/// One accent's colours in both appearances, its picker swatch and the fill
/// behind white labels.
pub struct AccentColors {
    pub light: Rgba,
    pub dark: Rgba,
    pub fill: Rgba,
    pub on_fill: Rgba,
    pub selection: Rgba,
}

impl AccentColors {
    pub fn foreground(&self, appearance: WindowAppearance) -> Rgba {
        if is_dark(appearance) { self.dark } else { self.light }
    }
}

impl AccentChoice {
    pub fn colors(self) -> AccentColors {
        match self {
";

const SEMANTIC_COLORS: &str = "
/// A colour with a value for each window appearance.
#[derive(Clone, Copy)]
pub struct AppearanceColor {
    light: u32,
    dark: u32,
}

impl AppearanceColor {
    pub fn resolve(&self, appearance: WindowAppearance) -> Rgba {
        rgba(if is_dark(appearance) { self.dark } else { self.light })
    }
}

pub enum Theme {}

impl Theme {
";

const TEXT: &str = "
/// The font and measurements of a text role.
pub struct ThemeText {
    pub family: &'static str,
    pub size: Pixels,
    pub line_height: Option<Pixels>,
    pub tracking: Pixels,
    pub weight: FontWeight,
}

impl ThemeText {
";

const ICON: &str = "
/// A glyph's reference size and weight.
pub struct ThemeIcon {
    pub size: Pixels,
    pub weight: FontWeight,
}

impl ThemeIcon {
    /// The box size for a Material Symbol.
    pub fn symbol_size(&self) -> Pixels {
        self.size * Self::SYMBOL_SCALE
    }

    /// The box size for a Material Symbol that includes a circle.
    pub fn circle_symbol_size(&self) -> Pixels {
        self.size * Self::CIRCLE_SYMBOL_SCALE
    }

";
