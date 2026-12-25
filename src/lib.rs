use gtk::prelude::*;
use gtk4 as gtk;

mod custom;
pub use custom::{CustomTheme, ThemeError, ThemePalette, THEME_VARS, validate_css_colour};

const CS_GHD: &str = include_str!("styles/schemes/ghd.css");
const CS_MIDNIGHT_NAVY: &str = include_str!("styles/schemes/midnight_navy.css");
const CS_CRIMSOM_DUSK: &str = include_str!("styles/schemes/crimson_dusk.css");
const CS_FOREST: &str = include_str!("styles/schemes/forest.css");
const CS_AMBER_TERMINAL: &str = include_str!("styles/schemes/amber_terminal.css");
const CS_ARCTIC: &str = include_str!("styles/schemes/arctic.css");
const CS_SAND: &str = include_str!("styles/schemes/sand.css");
const CS_SLATE_OCEAN: &str = include_str!("styles/schemes/slate_ocean.css");
const CS_ROSE_QUARTZ: &str = include_str!("styles/schemes/rose_quartz.css");
const CS_MOSS_N_STONE: &str = include_str!("styles/schemes/moss_&_stone.css");
const CS_VIOLET_DUSK: &str = include_str!("styles/schemes/violet_dusk.css");
const CS_COPPER_N_ASH: &str = include_str!("styles/schemes/copper_&_ash.css");
const CS_ICE_N_STEEL: &str = include_str!("styles/schemes/ice_&_steel.css");
const CS_EMBER: &str = include_str!("styles/schemes/ember.css");
const CS_TEAL_FOG: &str = include_str!("styles/schemes/teal_fog.css");

const LOOK_N_FEEL: &str = include_str!("styles/look_&_feel.css");

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize, Default, strum_macros::VariantNames, strum_macros::FromRepr)]
pub enum Themes {
  System,
  Adwaita,
  #[default]
  GHD,
  MidNightNavy,
  CrimsonDusk,
  Forest,
  AmberTerminal,
  Arctic,
  Sand,
  SlateOcean,
  RoseQuartz,
  MossStone,
  VioletDusk,
  CopperAsh,
  IceSteel,
  Ember,
  TealFog,
  Custom,
}

impl std::fmt::Display for Themes {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { write!(f, "{self:?}") }
}

impl Themes {
  const GTK_THEME_NAME: &str = "gtk-theme-name";

  /// returns all the available themes
  pub fn list() -> Vec<String> {
    use strum::VariantNames;
    Self::VARIANTS.iter().map(|s| s.to_string()).collect()
  }

  pub(crate) fn built_in_css(&self) -> Result<&'static str, ThemeError> {
    match self {
      Themes::System | Themes::Adwaita | Themes::Custom => Err(ThemeError::new(format!("{self:?} has no bundled palette"))),
      Themes::GHD => Ok(CS_GHD),
      Themes::MidNightNavy => Ok(CS_MIDNIGHT_NAVY),
      Themes::CrimsonDusk => Ok(CS_CRIMSOM_DUSK),
      Themes::Forest => Ok(CS_FOREST),
      Themes::AmberTerminal => Ok(CS_AMBER_TERMINAL),
      Themes::Arctic => Ok(CS_ARCTIC),
      Themes::Sand => Ok(CS_SAND),
      Themes::SlateOcean => Ok(CS_SLATE_OCEAN),
      Themes::RoseQuartz => Ok(CS_ROSE_QUARTZ),
      Themes::MossStone => Ok(CS_MOSS_N_STONE),
      Themes::VioletDusk => Ok(CS_VIOLET_DUSK),
      Themes::CopperAsh => Ok(CS_COPPER_N_ASH),
      Themes::IceSteel => Ok(CS_ICE_N_STEEL),
      Themes::Ember => Ok(CS_EMBER),
      Themes::TealFog => Ok(CS_TEAL_FOG),
    }
  }

  fn get_theme(&self, custom: &CustomTheme) -> String {
    if let Themes::Custom = self {
      return custom.css();
    }
    let Ok(scheme) = self.built_in_css() else { return String::new() };
    let mut cs = scheme.to_string();
    cs.push_str(LOOK_N_FEEL);
    cs
  }

  /// returns the current selected gtk::InterfaceColorScheme whether dark or light
  pub fn interface_scheme() -> gtk::InterfaceColorScheme { gtk::Settings::default().unwrap().gtk_interface_color_scheme() }

  /// returns gtk::InterfaceColorScheme::Dark if true and gtk::InterfaceColorScheme::Light if false
  pub fn scheme_from_bool(v: bool) -> gtk::InterfaceColorScheme { if v == true { gtk::InterfaceColorScheme::Dark } else { gtk::InterfaceColorScheme::Light } }

  /// sets the gtk::InterfaceColorScheme
  pub fn set_interface_scheme(css_provider: &gtk::CssProvider, scheme: gtk::InterfaceColorScheme) {
    gtk::Settings::default().expect("Failed to get Settings").set_gtk_interface_color_scheme(scheme); //for Adwaita,
    css_provider.set_prefers_color_scheme(scheme); // for all other themes
  }

  /// registers a css provider on the default display at application priority;
  /// GTK reorders a provider that is registered twice to the front of its
  /// priority group, which would let the theme css override every provider
  /// registered after it, so this must be called exactly once per provider,
  /// before any other provider is registered
  pub fn register(css_provider: &gtk::CssProvider) {
    gtk::style_context_add_provider_for_display(&gtk::gdk::Display::default().unwrap(), css_provider, gtk::STYLE_PROVIDER_PRIORITY_APPLICATION);
  }

  /// sets the theme and scheme (dark / light) variation
  pub fn set(&self, css_provider: &gtk::CssProvider, colour_scheme: Option<gtk::InterfaceColorScheme>) -> Self {
    self.set_with_custom(css_provider, colour_scheme, &CustomTheme::default())
  }

  /// sets the theme and scheme (dark / light) variation with a loaded custom palette
  pub fn set_with_custom(&self, css_provider: &gtk::CssProvider, colour_scheme: Option<gtk::InterfaceColorScheme>, custom: &CustomTheme) -> Self {
    let set = gtk::Settings::default().unwrap();

    match self {
      Themes::System => set.reset_property(Self::GTK_THEME_NAME),
      _ => set.set_property(Self::GTK_THEME_NAME, "Adwaita"),
    }

    css_provider.load_from_string(&self.get_theme(custom));

    let scheme = if let Some(c) = colour_scheme { c } else { Themes::interface_scheme() };
    Self::set_interface_scheme(&css_provider, scheme);

    *self
  }
}
