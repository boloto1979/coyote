use std::io;
use std::path::{Path, PathBuf};

use app_core::product;

use crate::BACKGROUND_FLAG;

pub fn is_enabled() -> bool {
    entry_path().is_ok_and(|path| path.exists())
}

pub fn set_enabled(enabled: bool) -> io::Result<()> {
    apply(&entry_path()?, &std::env::current_exe()?, enabled)
}

fn apply(path: &Path, executable: &Path, enabled: bool) -> io::Result<()> {
    if enabled {
        if let Some(directory) = path.parent() {
            std::fs::create_dir_all(directory)?;
        }
        std::fs::write(path, entry(executable))
    } else {
        match std::fs::remove_file(path) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
            _ => Ok(()),
        }
    }
}

fn entry_path() -> io::Result<PathBuf> {
    dirs::config_dir()
        .map(|path| path.join(format!("autostart/{}.desktop", product::ID)))
        .ok_or_else(|| io::Error::other("configuration directory not found"))
}

fn entry(executable: &Path) -> String {
    format!(
        "[Desktop Entry]\nType=Application\nName={}\nExec={} {BACKGROUND_FLAG}\nIcon={}\nTerminal=false\n",
        product::NAME,
        quote(&executable.to_string_lossy()),
        product::ID,
    )
}

fn quote(argument: &str) -> String {
    let mut quoted = String::from("\"");
    for character in argument.chars() {
        match character {
            '\\' => quoted.push_str("\\\\\\\\"),
            '"' | '`' | '$' => {
                quoted.push_str("\\\\");
                quoted.push(character);
            }
            '%' => quoted.push_str("%%"),
            _ => quoted.push(character),
        }
    }
    quoted.push('"');
    quoted
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn entry_starts_hidden_and_quotes_path() {
        let content = entry(Path::new("/home/a b/50%/$app"));
        assert!(content.contains("Exec=\"/home/a b/50%%/\\\\$app\" --background\n"));
        assert!(content.starts_with("[Desktop Entry]\nType=Application\n"));
    }

    #[test]
    fn turning_on_and_off_is_repeatable() {
        let directory = std::env::temp_dir().join(format!("autostart-{}", std::process::id()));
        let path = directory.join("nested/app.desktop");
        for _ in 0..2 {
            apply(&path, Path::new("/bin/app"), true).expect("enabled");
            assert!(path.exists());
        }
        for _ in 0..2 {
            apply(&path, Path::new("/bin/app"), false).expect("disabled");
            assert!(!path.exists());
        }
        std::fs::remove_dir_all(directory).expect("removed");
    }
}
