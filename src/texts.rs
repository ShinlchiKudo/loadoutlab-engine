//! Texts: everything a game says, from a language file.
//!
//! The files use Fluent (`.ftl`): one message per line, `name = text`, with values in curly
//! brackets: `you-win = You win { $chips } chips.` A translation is a second file with the
//! same names, so the code never changes for a new language.

use std::io;
use std::path::Path;

// The concurrent kind may go to another thread, and that is where a game loads.
use fluent_bundle::concurrent::FluentBundle;
use fluent_bundle::{FluentArgs, FluentResource};
use unic_langid::LanguageIdentifier;

/// A value for a message: a number or a text, for example `100.into()` or `"Flo".into()`.
pub use fluent_bundle::FluentValue as TextValue;

/// All texts of one language.
pub struct Texts {
    /// Fluent's collection of messages.
    bundle: FluentBundle<FluentResource>,
}

impl Texts {
    /// Loads a language file. Its name is the language: `en.ftl` is English, `de.ftl` German.
    pub fn load(path: impl AsRef<Path>) -> io::Result<Self> {
        let path = path.as_ref();
        let name = path.file_stem().unwrap_or_default().to_string_lossy();
        let language: LanguageIdentifier = name.parse().map_err(|_| {
            invalid(format!(
                "the file name \"{name}\" is not a language like \"en\""
            ))
        })?;
        let resource = FluentResource::try_new(std::fs::read_to_string(path)?)
            .map_err(|(_, errors)| invalid(format!("mistakes in the file: {errors:?}")))?;
        // Fluent needs the language for its plural rules (1 round, 2 rounds).
        let mut bundle = FluentBundle::new_concurrent(vec![language]);
        // Fluent would put invisible marks around every value, for languages written from
        // right to left. The font has no letters for them.
        bundle.set_use_isolating(false);
        bundle
            .add_resource(resource)
            .map_err(|errors| invalid(format!("a name is there twice: {errors:?}")))?;
        Ok(Self { bundle })
    }

    /// The text with this name. A missing one shows its name, so it is noticed on the screen.
    pub fn get(&self, name: &str) -> String {
        self.with(name, &[])
    }

    /// The text with this name and its values: `texts.with("you-win", &[("chips", 100.into())])`.
    pub fn with(&self, name: &str, values: &[(&str, TextValue)]) -> String {
        let Some(pattern) = self.bundle.get_message(name).and_then(|m| m.value()) else {
            return name.to_string();
        };
        let args: FluentArgs = values.iter().cloned().collect();
        // A missing value isn't fatal: Fluent writes its name into the text instead.
        let mut errors = Vec::new();
        self.bundle
            .format_pattern(pattern, Some(&args), &mut errors)
            .into_owned()
    }
}

/// An error for a file that could be read but makes no sense.
fn invalid(message: String) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message)
}
