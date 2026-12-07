//! Sons de alarme para escolher: os que o sistema já tem instalados (o
//! Mosaic não traz sons próprios nem da Microsoft).

use std::fs;
use std::path::{Path, PathBuf};

use serde::Serialize;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recognizes_audio_files() {
        assert!(is_audio_file(Path::new("/a/bell.oga")));
        assert!(is_audio_file(Path::new("/a/BELL.WAV")));
        assert!(is_audio_file(Path::new("song.mp3")));
        assert!(!is_audio_file(Path::new("/a/index.theme")));
        assert!(!is_audio_file(Path::new("/a/README")));
    }

    #[test]
    fn names_come_from_the_file_name() {
        assert_eq!(build_sound_name(Path::new("/x/crossing-bell.oga")), "Crossing bell");
        assert_eq!(build_sound_name(Path::new("alarm_clock-elapsed.oga")), "Alarm clock elapsed");
        assert_eq!(build_sound_name(Path::new("/x/bird.oga")), "Bird");
    }

    #[test]
    fn list_starts_with_the_default_and_is_sorted() {
        let list = build_sound_list(vec![
            PathBuf::from("/s/swing.ogg"),
            PathBuf::from("/s/index.theme"),
            PathBuf::from("/s/bird.oga"),
            PathBuf::from("/t/bird.oga"),
        ]);
        let names: Vec<&str> = list.iter().map(|s| s.name.as_str()).collect();
        assert_eq!(names, vec![DEFAULT_SOUND_NAME, "Bird", "Swing"]);
        assert_eq!(list[0].path, "");
        assert_eq!(list[1].path, "/s/bird.oga");
    }

    #[test]
    fn empty_system_still_offers_the_default() {
        assert_eq!(build_sound_list(Vec::new()), vec![Sound { path: String::new(), name: DEFAULT_SOUND_NAME.to_string() }]);
    }
}

/// O primeiro da lista: `sound` vazio no alarms.json, o shell escolhe o som.
pub const DEFAULT_SOUND_NAME: &str = "Padrão";

const AUDIO_EXTENSIONS: [&str; 6] = ["oga", "ogg", "opus", "wav", "flac", "mp3"];

/// Pastas cujos arquivos de áudio viram opções.
const SOUND_DIRS: [&str; 2] = ["/usr/share/mosaic/sounds/alarms", "/usr/share/sounds/gnome/default/alarms"];

/// Sons soltos do tema freedesktop que servem de alarme.
const SOUND_FILES: [&str; 3] = [
    "/usr/share/sounds/freedesktop/stereo/alarm-clock-elapsed.oga",
    "/usr/share/sounds/freedesktop/stereo/bell.oga",
    "/usr/share/sounds/freedesktop/stereo/phone-incoming-call.oga",
];

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Sound {
    /// Caminho absoluto; vazio = padrão.
    pub path: String,
    pub name: String,
}

pub fn is_audio_file(path: &Path) -> bool {
    path.extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| AUDIO_EXTENSIONS.contains(&ext.to_ascii_lowercase().as_str()))
}

/// "crossing-bell.oga" -> "Crossing bell".
pub fn build_sound_name(path: &Path) -> String {
    let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or_default();
    capitalize(&stem.replace(['-', '_'], " "))
}

fn capitalize(text: &str) -> String {
    let mut chars = text.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().chain(chars).collect(),
        None => String::new(),
    }
}

/// "Padrão" e depois os arquivos de áudio em ordem de nome, sem nomes repetidos.
pub fn build_sound_list(paths: Vec<PathBuf>) -> Vec<Sound> {
    let mut sounds: Vec<Sound> = paths
        .into_iter()
        .filter(|path| is_audio_file(path))
        .map(|path| Sound { name: build_sound_name(&path), path: path.to_string_lossy().into_owned() })
        .collect();
    sounds.sort_by(|a, b| a.name.cmp(&b.name));
    sounds.dedup_by(|a, b| a.name == b.name);
    std::iter::once(default_sound()).chain(sounds).collect()
}

fn default_sound() -> Sound {
    Sound { path: String::new(), name: DEFAULT_SOUND_NAME.to_string() }
}

/// Procura nas pastas do sistema e em ~/.local/share/mosaic/sounds/alarms.
pub fn find_sounds() -> Vec<Sound> {
    let mut paths: Vec<PathBuf> = SOUND_FILES.iter().copied().map(PathBuf::from).filter(|p| p.exists()).collect();
    paths.extend(SOUND_DIRS.iter().flat_map(|dir| list_dir(Path::new(dir))));
    paths.extend(list_dir(&user_sound_dir()));
    build_sound_list(paths)
}

fn user_sound_dir() -> PathBuf {
    std::env::var("XDG_DATA_HOME")
        .ok()
        .filter(|p| !p.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(std::env::var("HOME").unwrap_or_default()).join(".local/share"))
        .join("mosaic/sounds/alarms")
}

fn list_dir(dir: &Path) -> Vec<PathBuf> {
    fs::read_dir(dir)
        .map(|entries| entries.filter_map(|e| e.ok().map(|e| e.path())).collect())
        .unwrap_or_default()
}
