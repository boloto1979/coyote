use std::collections::HashSet;
use std::ffi::OsStr;
use std::path::PathBuf;
use std::{fs, io};

const EXTENSION: &str = "wav";

pub struct Recordings(PathBuf);

impl Recordings {
    pub fn new(directory: PathBuf) -> Self {
        Self(directory)
    }

    pub fn find(&self, article_id: i64) -> Option<Vec<u8>> {
        fs::read(self.path(article_id)).ok()
    }

    pub fn save(&self, article_id: i64, audio: &[u8]) -> io::Result<()> {
        fs::create_dir_all(&self.0)?;
        let path = self.path(article_id);
        let partial = path.with_extension("partial");
        fs::write(&partial, audio)?;
        fs::rename(partial, path)
    }

    pub fn keep_only(&self, article_ids: impl IntoIterator<Item = i64>) -> io::Result<()> {
        let kept: HashSet<_> = article_ids.into_iter().map(|id| self.path(id)).collect();
        let entries = match fs::read_dir(&self.0) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
            entries => entries?,
        };
        for entry in entries {
            let path = entry?.path();
            if path.extension() == Some(OsStr::new(EXTENSION)) && !kept.contains(&path) {
                fs::remove_file(path)?;
            }
        }
        Ok(())
    }

    fn path(&self, article_id: i64) -> PathBuf {
        self.0.join(format!("{article_id}.{EXTENSION}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recordings_last_while_the_article_is_listed() -> io::Result<()> {
        let directory = std::env::temp_dir().join(format!("recordings-{}", std::process::id()));
        let recordings = Recordings::new(directory.clone());
        recordings.keep_only([])?;
        recordings.save(1, b"one")?;
        recordings.save(2, b"two")?;
        recordings.keep_only([2, 3])?;
        assert_eq!(recordings.find(1), None);
        assert_eq!(recordings.find(2).as_deref(), Some(b"two".as_slice()));
        fs::remove_dir_all(directory)
    }
}
