use crate::Themes;
use std::{collections::BTreeMap, fmt, path::Path};

pub const THEME_VARS: [&str; 11] = [
  "bg-main",
  "bg-secondary",
  "fg-main",
  "fg-secondary",
  "accent",
  "accent-fg",
  "danger",
  "border",
  "bg-disabled",
  "fg-disabled",
  "icon-color",
];

const COLOUR_SPACES: [&str; 15] = ["srgb", "srgb-linear", "display-p3", "a98-rgb", "prophoto-rgb", "rec2020", "lab", "oklab", "xyz", "xyz-d50", "xyz-d65", "hsl", "hwb", "lch", "oklch"];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ThemeError(String);

impl ThemeError {
  pub(crate) fn new(message: impl Into<String>) -> Self { Self(message.into()) }
}

impl fmt::Display for ThemeError {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { f.write_str(&self.0) }
}

impl std::error::Error for ThemeError {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ThemePalette {
  pub bg_main: String,
  pub bg_secondary: String,
  pub fg_main: String,
  pub fg_secondary: String,
  pub accent: String,
  pub accent_fg: String,
  pub danger: String,
  pub border: String,
  pub bg_disabled: String,
  pub fg_disabled: String,
  pub icon_color: String,
}

impl ThemePalette {
  fn empty() -> Self {
    Self {
      bg_main: String::new(),
      bg_secondary: String::new(),
      fg_main: String::new(),
      fg_secondary: String::new(),
      accent: String::new(),
      accent_fg: String::new(),
      danger: String::new(),
      border: String::new(),
      bg_disabled: String::new(),
      fg_disabled: String::new(),
      icon_color: String::new(),
    }
  }

  pub fn get(&self, var: &str) -> &str {
    let var = normalise_var(var);
    match var {
      "bg-main" => &self.bg_main,
      "bg-secondary" => &self.bg_secondary,
      "fg-main" => &self.fg_main,
      "fg-secondary" => &self.fg_secondary,
      "accent" => &self.accent,
      "accent-fg" => &self.accent_fg,
      "danger" => &self.danger,
      "border" => &self.border,
      "bg-disabled" => &self.bg_disabled,
      "fg-disabled" => &self.fg_disabled,
      "icon-color" => &self.icon_color,
      _ => "",
    }
  }

  pub fn set(&mut self, var: &str, value: impl Into<String>) -> Result<(), ThemeError> {
    let value = value.into();
    validate_css_colour(&value)?;
    let slot = match normalise_var(var) {
      "bg-main" => &mut self.bg_main,
      "bg-secondary" => &mut self.bg_secondary,
      "fg-main" => &mut self.fg_main,
      "fg-secondary" => &mut self.fg_secondary,
      "accent" => &mut self.accent,
      "accent-fg" => &mut self.accent_fg,
      "danger" => &mut self.danger,
      "border" => &mut self.border,
      "bg-disabled" => &mut self.bg_disabled,
      "fg-disabled" => &mut self.fg_disabled,
      "icon-color" => &mut self.icon_color,
      _ => return Err(ThemeError::new(format!("Unknown theme variable {var}"))),
    };
    *slot = value;
    Ok(())
  }

  fn from_declarations(decls: &BTreeMap<String, String>, base: Option<&Self>) -> Result<Self, ThemeError> {
    let mut palette = base.cloned().unwrap_or_else(Self::empty);
    for var in THEME_VARS {
      let value = decls.get(var).cloned().or_else(|| base.map(|p| p.get(var).to_string())).unwrap_or_default();
      if value.is_empty() {
        return Err(ThemeError::new(format!("Missing --{var}")));
      }
      validate_css_colour(&value)?;
      palette.set(var, value)?;
    }
    Ok(palette)
  }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CustomTheme {
  pub name: String,
  pub light: ThemePalette,
  pub dark: ThemePalette,
}

impl Default for CustomTheme {
  fn default() -> Self { Self::from_theme(Themes::GHD).expect("the bundled GHD theme is valid") }
}

impl CustomTheme {
  pub fn from_theme(theme: Themes) -> Result<Self, ThemeError> {
    let css = theme.built_in_css()?;
    Self::from_css(css)
  }

  pub fn from_css(css: &str) -> Result<Self, ThemeError> {
    reject_comments_in_values(css)?;
    let clean = strip_comments(css);
    let (light_block, after_light) = take_block(&clean, 0, ":root")?;
    let light = ThemePalette::from_declarations(&parse_declarations(light_block)?, None)?;
    let (media_block, after_media) = take_block(&clean, after_light, "@media (prefers-color-scheme: dark)")?;
    let (dark_root, after_dark) = take_block(media_block, 0, ":root")?;
    if !clean[after_media..].trim().is_empty() || !media_block[after_dark..].trim().is_empty() {
      return Err(ThemeError::new("Unexpected CSS after the theme palette"));
    }
    let dark = ThemePalette::from_declarations(&parse_declarations(dark_root)?, Some(&light))?;
    Ok(Self { name: name_from_css(css), light, dark })
  }

  pub fn palette(&self, dark: bool) -> &ThemePalette {
    if dark { &self.dark } else { &self.light }
  }

  pub fn palette_mut(&mut self, dark: bool) -> &mut ThemePalette {
    if dark { &mut self.dark } else { &mut self.light }
  }

  pub fn validate(&self) -> Result<(), ThemeError> {
    for var in THEME_VARS {
      validate_css_colour(self.light.get(var))?;
      validate_css_colour(self.dark.get(var))?;
    }
    Ok(())
  }

  pub fn light_block(&self) -> String { declaration_block(&self.light) }

  pub fn dark_block(&self) -> String { declaration_block(&self.dark) }

  pub fn palette_css(&self) -> String {
    let name = safe_name(&self.name);
    format!("/* Muramasa theme: {name} */\n\n{}\n@media (prefers-color-scheme: dark) {{\n{}}}\n", self.light_block(), indent(&self.dark_block()))
  }

  pub fn css(&self) -> String { format!("{}\n{}", self.palette_css(), crate::LOOK_N_FEEL) }

  pub fn export_to(&self, path: &Path) -> Result<(), ThemeError> {
    self.validate()?;
    if let Some(parent) = path.parent() {
      std::fs::create_dir_all(parent).map_err(|e| ThemeError::new(format!("Failed to create {:?}: {e}", parent)))?;
    }
    std::fs::write(path, self.palette_css()).map_err(|e| ThemeError::new(format!("Failed to write {:?}: {e}", path)))
  }

  pub fn import_from(path: &Path) -> Result<Self, ThemeError> {
    let css = std::fs::read_to_string(path).map_err(|e| ThemeError::new(format!("Failed to read {:?}: {e}", path)))?;
    let theme = Self::from_css(&css)?;
    theme.validate()?;
    Ok(theme)
  }
}

pub fn validate_css_colour(value: &str) -> Result<(), ThemeError> {
  let value = value.trim();
  if value.is_empty() {
    return Err(ThemeError::new("Empty colour value"));
  }
  if value.chars().any(|c| matches!(c, ';' | '{' | '}' | '\n' | '\r' | '\\' | '!' | '@')) || value.contains("/*") || value.contains("*/") {
    return Err(ThemeError::new(format!("Invalid characters in colour value {value:?}")));
  }
  if !balanced_parens(value) {
    return Err(ThemeError::new(format!("Unbalanced parentheses in colour value {value:?}")));
  }
  let lower = value.to_ascii_lowercase();
  if lower.contains("url(") || lower.contains("attr(") {
    return Err(ThemeError::new(format!("Unsupported function in colour value {value:?}")));
  }
  validate_vars(value)?;
  validate_colour_mix(value)?;
  Ok(())
}

fn normalise_var(var: &str) -> &str { var.strip_prefix("--").unwrap_or(var) }

fn safe_name(name: &str) -> String {
  name.trim().replace("*/", "* /").replace(['\n', '\r'], " ")
}

fn strip_comments(input: &str) -> String {
  let mut out = String::with_capacity(input.len());
  let mut chars = input.chars().peekable();
  while let Some(c) = chars.next() {
    if c == '/' && chars.peek() == Some(&'*') {
      chars.next();
      let mut prev = ' ';
      while let Some(next) = chars.next() {
        if prev == '*' && next == '/' {
          break;
        }
        prev = next;
      }
      out.push(' ');
    } else {
      out.push(c);
    }
  }
  out
}

fn matching_brace(input: &str, open: usize) -> Option<usize> {
  let mut depth = 0usize;
  for (i, c) in input[open..].char_indices() {
    match c {
      '{' => depth += 1,
      '}' => {
        depth -= 1;
        if depth == 0 {
          return Some(open + i);
        }
      }
      _ => {}
    }
  }
  None
}

fn take_block<'a>(input: &'a str, from: usize, marker: &str) -> Result<(&'a str, usize), ThemeError> {
  let rest = input.get(from..).ok_or_else(|| ThemeError::new("CSS position is out of range"))?;
  let trimmed = rest.trim_start();
  if !trimmed.starts_with(marker) {
    return Err(ThemeError::new(format!("Missing {marker}")));
  }
  let start = from + (rest.len() - trimmed.len());
  let after_marker = start + marker.len();
  let open = after_marker + input[after_marker..].find('{').ok_or_else(|| ThemeError::new(format!("Missing block after {marker}")))?;
  if !input[after_marker..open].trim().is_empty() {
    return Err(ThemeError::new(format!("Unexpected CSS before {marker} block")));
  }
  let close = matching_brace(input, open).ok_or_else(|| ThemeError::new(format!("Unclosed block after {marker}")))?;
  Ok((&input[open + 1..close], close + 1))
}

fn reject_comments_in_values(css: &str) -> Result<(), ThemeError> {
  for line in css.lines() {
    if line.trim_start().starts_with("/*") {
      continue;
    }
    if let Some(colon) = line.find(':') {
      let value = &line[colon + 1..];
      if value.contains("/*") || value.contains("*/") {
        return Err(ThemeError::new("Comments are not allowed inside colour values"));
      }
    }
  }
  Ok(())
}

fn parse_declarations(block: &str) -> Result<BTreeMap<String, String>, ThemeError> {
  let declarations: Vec<&str> = block.split(';').collect();
  let mut out = BTreeMap::new();
  for (i, declaration) in declarations.iter().enumerate() {
    let declaration = declaration.trim();
    if declaration.is_empty() {
      if i + 1 == declarations.len() {
        continue;
      }
      return Err(ThemeError::new("Empty CSS declaration"));
    }
    let Some((name, value)) = declaration.split_once(':') else {
      return Err(ThemeError::new(format!("Invalid CSS declaration {declaration:?}")));
    };
    let name = name.trim();
    let Some(var) = name.strip_prefix("--") else {
      return Err(ThemeError::new(format!("Unknown CSS property {name:?}")));
    };
    if !THEME_VARS.contains(&var) {
      return Err(ThemeError::new(format!("Unknown theme variable {var:?}")));
    }
    if out.contains_key(var) {
      return Err(ThemeError::new(format!("Duplicate theme variable --{var}")));
    }
    let value = value.trim();
    validate_css_colour(value)?;
    out.insert(var.to_string(), value.to_string());
  }
  Ok(out)
}

fn name_from_css(css: &str) -> String {
  let Some(start) = css.find("/* Muramasa theme:") else { return "Custom".into() };
  let rest = &css[start + "/* Muramasa theme:".len()..];
  let Some(end) = rest.find("*/") else { return "Custom".into() };
  let name = rest[..end].trim();
  if name.is_empty() { "Custom".into() } else { name.to_string() }
}

fn declaration_block(palette: &ThemePalette) -> String {
  let mut out = String::from(":root {\n");
  for var in THEME_VARS {
    out.push_str(&format!("  --{var}: {};\n", palette.get(var)));
  }
  out.push_str("}\n");
  out
}

fn indent(text: &str) -> String {
  text.lines().map(|line| format!("  {line}\n")).collect()
}

fn balanced_parens(value: &str) -> bool {
  let mut depth = 0i32;
  for c in value.chars() {
    match c {
      '(' => depth += 1,
      ')' => {
        depth -= 1;
        if depth < 0 {
          return false;
        }
      }
      _ => {}
    }
  }
  depth == 0
}

fn paren_end(input: &str, open: usize) -> Option<usize> {
  let mut depth = 0i32;
  for (i, c) in input[open..].char_indices() {
    match c {
      '(' => depth += 1,
      ')' => {
        depth -= 1;
        if depth == 0 {
          return Some(open + i);
        }
      }
      _ => {}
    }
  }
  None
}

fn find_function<'a>(value: &'a str, name: &str) -> Option<(usize, usize)> {
  let lower = value.to_ascii_lowercase();
  let start = lower.find(&format!("{name}("))?;
  let open = start + name.len();
  let end = paren_end(value, open)?;
  Some((open, end))
}

fn split_top_level(input: &str, separator: char) -> Vec<String> {
  let mut out = Vec::new();
  let mut depth = 0i32;
  let mut current = String::new();
  for c in input.chars() {
    match c {
      '(' => {
        depth += 1;
        current.push(c);
      }
      ')' => {
        depth -= 1;
        current.push(c);
      }
      c if c == separator && depth == 0 => {
        out.push(std::mem::take(&mut current));
      }
      _ => current.push(c),
    }
  }
  out.push(current);
  out
}

fn validate_vars(value: &str) -> Result<(), ThemeError> {
  let lower = value.to_ascii_lowercase();
  let mut from = 0usize;
  while let Some(offset) = lower[from..].find("var(") {
    let open = from + offset + 3;
    let Some(close) = paren_end(value, open) else { return Err(ThemeError::new(format!("Unclosed var() in {value:?}"))) };
    let arg = value[open + 1..close].trim();
    if let Some((name, fallback)) = arg.split_once(',') {
      let _ = name;
      return Err(ThemeError::new(format!("var() fallback is not supported in {value:?}: {fallback:?}")));
    }
    let name = normalise_var(arg);
    if !THEME_VARS.contains(&name) {
      return Err(ThemeError::new(format!("Unknown theme variable {arg:?} in {value:?}")));
    }
    from = close + 1;
  }
  Ok(())
}

fn validate_colour_mix(value: &str) -> Result<(), ThemeError> {
  let Some((open, close)) = find_function(value, "color-mix") else { return Ok(()) };
  let args = &value[open + 1..close];
  let parts = split_top_level(args, ',');
  if parts.len() != 3 {
    return Err(ThemeError::new(format!("color-mix() needs a method and two colours in {value:?}")));
  }
  let method = parts[0].trim();
  let Some(space) = method.strip_prefix("in ").map(str::trim) else {
    return Err(ThemeError::new(format!("color-mix() method is missing in {value:?}")));
  };
  if !COLOUR_SPACES.contains(&space.to_ascii_lowercase().as_str()) {
    return Err(ThemeError::new(format!("Unsupported color-mix() space {space:?}")));
  }
  for stop in &parts[1..] {
    let stop = stop.trim();
    let colour = strip_percentage(stop);
    validate_css_colour(colour)?;
  }
  if close + 1 < value.len() {
    let rest = value[close + 1..].trim();
    if !rest.is_empty() {
      return Err(ThemeError::new(format!("Unexpected text after color-mix() in {value:?}")));
    }
  }
  Ok(())
}

fn strip_percentage(stop: &str) -> &str {
  let mut parts = stop.rsplitn(2, char::is_whitespace);
  let last = parts.next().unwrap_or("");
  if last.ends_with('%') && last[..last.len() - 1].parse::<f64>().is_ok() {
    return parts.next().unwrap_or("").trim();
  }
  stop.trim()
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn every_built_in_theme_extracts_both_palettes() {
    for theme in [Themes::GHD, Themes::MidNightNavy, Themes::CrimsonDusk, Themes::Forest, Themes::AmberTerminal, Themes::Arctic, Themes::Sand, Themes::SlateOcean, Themes::RoseQuartz, Themes::MossStone, Themes::VioletDusk, Themes::CopperAsh, Themes::IceSteel, Themes::Ember, Themes::TealFog] {
      let custom = CustomTheme::from_theme(theme).unwrap_or_else(|e| panic!("{theme:?}: {e}"));
      custom.validate().unwrap();
      for var in THEME_VARS {
        assert!(!custom.light.get(var).is_empty(), "{theme:?} --{var}");
        assert!(!custom.dark.get(var).is_empty(), "{theme:?} dark --{var}");
      }
    }
  }

  #[test]
  fn dark_palette_inherits_missing_declarations() {
    let custom = CustomTheme::from_theme(Themes::GHD).unwrap();
    assert_eq!(custom.light.get("accent"), "#8c182c");
    assert_eq!(custom.dark.get("accent"), "#8c182c");
    assert_eq!(custom.light.get("fg-secondary"), "#732633");
  }

  #[test]
  fn generated_css_round_trips() {
    let mut custom = CustomTheme::from_theme(Themes::GHD).unwrap();
    custom.name = "Test Theme".into();
    custom.dark.set("danger", "color-mix(in oklab, #112233, var(--fg-main) 25%)").unwrap();
    let css = custom.palette_css();
    let loaded = CustomTheme::from_css(&css).unwrap();
    assert_eq!(loaded, custom);
    assert_eq!(loaded.dark.get("danger"), "color-mix(in oklab, #112233, var(--fg-main) 25%)");
  }

  #[test]
  fn built_in_css_imports_as_a_custom_theme() {
    let css = Themes::GHD.built_in_css().unwrap();
    let custom = CustomTheme::from_css(css).unwrap();
    assert_eq!(custom.light.get("border"), "color-mix(in oklab, var(--bg-secondary), var(--bg-main) 50%)");
  }

  #[test]
  fn colour_validation_accepts_mixes_and_vars() {
    validate_css_colour("#10141a").unwrap();
    validate_css_colour("rgba(16, 20, 26, 0.8)").unwrap();
    validate_css_colour("var(--fg-secondary)").unwrap();
    validate_css_colour("color-mix(in oklab, #b33a42, var(--fg-secondary) 20%)").unwrap();
    validate_css_colour("color-mix(in oklab, var(--bg-secondary), var(--bg-main) 50%)").unwrap();
  }

  #[test]
  fn colour_validation_rejects_escape_hatches() {
    assert!(validate_css_colour("red; color: blue").is_err());
    assert!(validate_css_colour("url(https://example.invalid/x.css)").is_err());
    assert!(validate_css_colour("var(--unknown)").is_err());
    assert!(validate_css_colour("color-mix(in oklab, red)").is_err());
    assert!(validate_css_colour("color-mix(in nope, red, blue)").is_err());
    assert!(validate_css_colour("color-mix(in oklab, red, blue").is_err());
  }

  #[test]
  fn import_rejects_unknown_variables() {
    let css = "/* Muramasa theme: Bad */\n:root {\n  --bg-main: #000;\n}\n@media (prefers-color-scheme: dark) {\n  :root {\n    --bg-main: #111;\n  }\n}\n";
    assert!(CustomTheme::from_css(css).is_err());
  }

  #[test]
  fn import_rejects_other_css() {
    let base = CustomTheme::default().palette_css();

    let selector = format!("{base}button {{ color: red; }}\n");
    assert!(CustomTheme::from_css(&selector).is_err());

    let property = base.replacen("--bg-main:", "color:", 1);
    assert!(CustomTheme::from_css(&property).is_err());

    let statement = format!("@import \"other.css\";\n{base}");
    assert!(CustomTheme::from_css(&statement).is_err());

    let comment_in_value = base.replacen(';', " /* not allowed */;", 1);
    assert!(CustomTheme::from_css(&comment_in_value).is_err());
  }
}
