//! Settings: a small text file the player can also open in an editor.
//!
//! The file is written in TOML: groups in square brackets, one `name = value` per line. The
//! engine reads and writes it; what the values mean is up to the game.

use std::fs;
use std::io;
use std::path::Path;

use toml::Table;

/// A value for a setting: a text, a whole number or yes/no, for example `"de".into()`,
/// `100.into()` or `true.into()`.
pub use toml::Value as SettingValue;

/// All settings of one file. A value that isn't there, or is of another kind, is `None`; the
/// game takes its default then, so one mistake in the file never spoils the others.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SettingsFile {
    /// The groups, each with its names and values.
    groups: Table,
}

impl SettingsFile {
    /// Reads the file. A missing or broken one counts as empty.
    pub fn load(path: impl AsRef<Path>) -> Self {
        let groups = fs::read_to_string(path)
            .ok()
            .and_then(|text| text.parse().ok())
            .unwrap_or_default();
        Self { groups }
    }

    /// Writes the file; its folder is created when needed.
    pub fn store(&self, path: impl AsRef<Path>) -> io::Result<()> {
        let path = path.as_ref();
        if let Some(folder) = path.parent() {
            fs::create_dir_all(folder)?;
        }
        let text = toml::to_string_pretty(&self.groups).map_err(io::Error::other)?;
        // First a temporary file, then a new name for it: so a crash in the middle never
        // leaves half a file behind.
        let temporary = path.with_extension("toml.tmp");
        fs::write(&temporary, text)?;
        fs::rename(&temporary, path)
    }

    /// The text with this name.
    pub fn text(&self, group: &str, name: &str) -> Option<&str> {
        self.value(group, name)?.as_str()
    }

    /// The whole number with this name.
    pub fn number(&self, group: &str, name: &str) -> Option<i64> {
        self.value(group, name)?.as_integer()
    }

    /// The yes (`true`) or no (`false`) with this name.
    pub fn flag(&self, group: &str, name: &str) -> Option<bool> {
        self.value(group, name)?.as_bool()
    }

    /// Sets a value: `file.set("general", "speed", 100.into())`.
    pub fn set(&mut self, group: &str, name: &str, value: SettingValue) {
        let entry = self
            .groups
            .entry(group)
            .or_insert_with(|| Table::new().into());
        // Something else with the name of the group can only be a mistake in the file.
        if !entry.is_table() {
            *entry = Table::new().into();
        }
        if let Some(group) = entry.as_table_mut() {
            group.insert(name.to_string(), value);
        }
    }

    /// The value with this name, whatever kind it is.
    fn value(&self, group: &str, name: &str) -> Option<&SettingValue> {
        self.groups.get(group)?.get(name)
    }
}

/// The language of the player's computer as two or three letters, for example `en` or `de`.
/// `None` when the system doesn't tell.
pub fn system_language() -> Option<String> {
    language_of(&sys_locale::get_locale()?)
}

/// The language in a name like `de-AT` or `de_AT.UTF-8`.
fn language_of(locale: &str) -> Option<String> {
    let language = locale.split(['-', '_', '.', '@']).next()?;
    let is_language = matches!(language.len(), 2 | 3)
        && language.chars().all(|letter| letter.is_ascii_alphabetic());
    is_language.then(|| language.to_ascii_lowercase())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A path in a fresh folder for one test.
    fn path(test: &str) -> std::path::PathBuf {
        let folder = std::env::temp_dir().join(format!("engine-{test}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        folder.join("settings.toml")
    }

    #[test]
    fn settings_come_back_from_the_file() {
        let path = path("roundtrip");
        let mut file = SettingsFile::default();
        file.set("general", "language", "de".into());
        file.set("general", "speed", 150.into());
        file.set("window", "fullscreen", true.into());
        file.store(&path).unwrap();
        let read = SettingsFile::load(&path);
        assert_eq!(read, file);
        assert_eq!(read.text("general", "language"), Some("de"));
        assert_eq!(read.number("general", "speed"), Some(150));
        assert_eq!(read.flag("window", "fullscreen"), Some(true));
        fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    #[test]
    fn a_wrong_value_spoils_only_itself_and_a_broken_file_counts_as_empty() {
        let path = path("broken");
        assert_eq!(SettingsFile::load(&path), SettingsFile::default());
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(
            &path,
            "window = 3\n[general]\nspeed = \"fast\"\nlanguage = \"de\"",
        )
        .unwrap();
        let mut file = SettingsFile::load(&path);
        assert_eq!(file.number("general", "speed"), None);
        assert_eq!(file.text("general", "language"), Some("de"));
        assert_eq!(file.flag("window", "fullscreen"), None);
        file.set("window", "fullscreen", false.into());
        assert_eq!(file.flag("window", "fullscreen"), Some(false));
        fs::write(&path, "[general\nspeed = ").unwrap();
        assert_eq!(SettingsFile::load(&path), SettingsFile::default());
        fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    #[test]
    fn the_language_is_the_first_part_of_the_name_of_the_system() {
        for (locale, language) in [
            ("de-DE", Some("de")),
            ("de_AT.UTF-8", Some("de")),
            ("EN", Some("en")),
            ("C.UTF-8", None),
            ("", None),
        ] {
            assert_eq!(language_of(locale).as_deref(), language);
        }
    }
}
