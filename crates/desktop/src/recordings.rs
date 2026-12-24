use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::{fs, io};

use app_core::VoiceSpeed;

use crate::bookmark::Bookmark;

const AUDIO: &str = "wav";
const SCRIPT: &str = "txt";
const BOOKMARK: &str = "json";

pub struct Recordings(PathBuf);

impl Recordings {
    pub fn new(directory: PathBuf) -> Self {
        Self(directory)
    }

    pub fn audio(&self, article_id: i64, speed: VoiceSpeed) -> Option<Vec<u8>> {
        fs::read(self.audio_path(article_id, speed)).ok()
    }

    pub fn save_audio(&self, article_id: i64, speed: VoiceSpeed, audio: &[u8]) -> io::Result<()> {
        self.save(&self.audio_path(article_id, speed), audio)
    }

    pub fn script(&self, article_id: i64) -> Option<String> {
        fs::read_to_string(self.script_path(article_id)).ok()
    }

    pub fn save_script(&self, article_id: i64, script: &str) -> io::Result<()> {
        self.save(&self.script_path(article_id), script.as_bytes())
    }

    pub fn bookmark(&self, article_id: i64) -> Option<Bookmark> {
        read_bookmark(&self.bookmark_path(article_id))
    }

    pub fn bookmarks(&self) -> Vec<Bookmark> {
        let entries = fs::read_dir(&self.0).into_iter().flatten().flatten();
        entries
            .map(|entry| entry.path())
            .filter(|path| path.extension().is_some_and(|found| found == BOOKMARK))
            .filter_map(|path| read_bookmark(&path))
            .collect()
    }

    pub fn save_bookmark(&self, bookmark: &Bookmark) -> io::Result<()> {
        let content = serde_json::to_vec(bookmark)?;
        self.save(&self.bookmark_path(bookmark.article_id), &content)
    }

    pub fn remove_bookmark(&self, article_id: i64) -> io::Result<()> {
        match fs::remove_file(self.bookmark_path(article_id)) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
            _ => Ok(()),
        }
    }

    pub fn keep_only(&self, article_ids: impl IntoIterator<Item = i64>) -> io::Result<()> {
        let kept: HashSet<_> = article_ids.into_iter().collect();
        let entries = match fs::read_dir(&self.0) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
            entries => entries?,
        };
        for entry in entries {
            let path = entry?.path();
            if article_of(&path).is_some_and(|id| !kept.contains(&id)) {
                fs::remove_file(path)?;
            }
        }
        Ok(())
    }

    fn save(&self, path: &Path, content: &[u8]) -> io::Result<()> {
        fs::create_dir_all(&self.0)?;
        let partial = path.with_extension("partial");
        fs::write(&partial, content)?;
        fs::rename(partial, path)
    }

    fn audio_path(&self, article_id: i64, speed: VoiceSpeed) -> PathBuf {
        let name = match speed {
            VoiceSpeed::Normal => article_id.to_string(),
            other => format!("{article_id}-{}", other.as_str()),
        };
        self.0.join(format!("{name}.{AUDIO}"))
    }

    fn script_path(&self, article_id: i64) -> PathBuf {
        self.0.join(format!("{article_id}.{SCRIPT}"))
    }

    fn bookmark_path(&self, article_id: i64) -> PathBuf {
        self.0.join(format!("{article_id}.{BOOKMARK}"))
    }
}

fn read_bookmark(path: &Path) -> Option<Bookmark> {
    serde_json::from_slice(&fs::read(path).ok()?).ok()
}

fn article_of(path: &Path) -> Option<i64> {
    let extension = path.extension()?;
    if ![AUDIO, SCRIPT, BOOKMARK]
        .iter()
        .any(|known| extension == *known)
    {
        return None;
    }
    let name = path.file_stem()?.to_str()?;
    name.split_once('-').map_or(name, |(id, _)| id).parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bookmark(id: i64) -> Bookmark {
        Bookmark::new(id, 30.0, 60.0).expect("valid bookmark")
    }

    #[test]
    fn recordings_last_while_the_article_is_listed() -> io::Result<()> {
        let directory = std::env::temp_dir().join(format!("recordings-{}", std::process::id()));
        let recordings = Recordings::new(directory.clone());
        recordings.keep_only([])?;
        for id in [1, 2] {
            recordings.save_script(id, "script")?;
            recordings.save_bookmark(&bookmark(id))?;
            recordings.save_audio(id, VoiceSpeed::Normal, b"normal")?;
            recordings.save_audio(id, VoiceSpeed::Fast, b"fast")?;
        }
        recordings.keep_only([2, 3])?;

        assert_eq!(recordings.script(1), None);
        assert_eq!(recordings.bookmark(1), None);
        assert_eq!(recordings.bookmark(2), Some(bookmark(2)));
        assert_eq!(recordings.bookmarks(), [bookmark(2)]);
        recordings.remove_bookmark(2)?;
        recordings.remove_bookmark(2)?;
        assert_eq!(recordings.bookmarks(), []);
        assert_eq!(recordings.audio(1, VoiceSpeed::Normal), None);
        assert_eq!(recordings.audio(1, VoiceSpeed::Fast), None);
        assert_eq!(recordings.script(2).as_deref(), Some("script"));
        let audio = |speed| recordings.audio(2, speed);
        assert_eq!(
            audio(VoiceSpeed::Normal).as_deref(),
            Some(b"normal".as_slice())
        );
        assert_eq!(audio(VoiceSpeed::Fast).as_deref(), Some(b"fast".as_slice()));
        assert_eq!(audio(VoiceSpeed::Slow), None);
        fs::remove_dir_all(directory)
    }
}
