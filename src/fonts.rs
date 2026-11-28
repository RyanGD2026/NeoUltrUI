/// A system font family name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FontFamily(&'static str);
impl FontFamily {
    /// Create a font family reference by its installed family name.
    pub const fn new(name: &'static str) -> Self { Self(name) }
    /// Get the family name used by the system font matcher.
    pub const fn name(self) -> &'static str { self.0 }
}

/// Common font family constants.
///
/// These names are resolved against fonts installed on the user's operating system.
pub struct Fonts;
impl Fonts {
    /// Cascadia Code, if installed.
    pub const CASCADIA_CODE: FontFamily = FontFamily::new("Cascadia Code");
    /// Inter, if installed.
    pub const INTER: FontFamily = FontFamily::new("Inter");
    /// Arial, if installed.
    pub const ARIAL: FontFamily = FontFamily::new("Arial");
    /// Segoe UI, if installed.
    pub const SEGOE_UI: FontFamily = FontFamily::new("Segoe UI");
    /// The operating system's common sans-serif fallback.
    pub const SYSTEM: FontFamily = FontFamily::new("sans-serif");
    /// The operating system's common monospace fallback.
    pub const MONOSPACE: FontFamily = FontFamily::new("monospace");
}
