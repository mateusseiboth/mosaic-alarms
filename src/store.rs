//! Leitura e escrita do ~/.config/mosaic/alarms.json. A escrita é atômica
//! (arquivo temporário + rename) para o shell nunca ler meio arquivo, e o
//! app relê o arquivo quando o shell o altera (alarme de uma vez desligado
//! depois de tocar, por exemplo).

use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use crate::alarm::{Alarm, AlarmsFile, parse_alarms_file, serialize_alarms_file};

#[cfg(test)]
mod tests {
    use super::*;

    /// Pasta temporária própria de cada teste.
    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("mosaic-alarms-test-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        dir
    }

    #[test]
    fn config_path_follows_xdg() {
        assert_eq!(
            build_config_path(Some("/cfg".to_string()), Some("/home/u".to_string())),
            PathBuf::from("/cfg/mosaic/alarms.json")
        );
        assert_eq!(
            build_config_path(None, Some("/home/u".to_string())),
            PathBuf::from("/home/u/.config/mosaic/alarms.json")
        );
        assert_eq!(
            build_config_path(Some(String::new()), Some("/home/u".to_string())),
            PathBuf::from("/home/u/.config/mosaic/alarms.json")
        );
    }

    #[test]
    fn atomic_write_creates_the_folder_and_leaves_no_temp_file() {
        let dir = scratch("write");
        let path = dir.join("mosaic/alarms.json");
        write_atomic(&path, "um").unwrap();
        write_atomic(&path, "dois").unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), "dois");
        assert!(!path.with_extension("json.tmp").exists());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn missing_file_reads_as_empty() {
        let dir = scratch("missing");
        assert_eq!(read_file(&dir.join("alarms.json")), AlarmsFile::default());
    }

    #[test]
    fn broken_file_reads_as_empty_and_is_kept_aside() {
        let dir = scratch("broken");
        let path = dir.join("alarms.json");
        write_atomic(&path, "{ quebrado").unwrap();
        assert_eq!(read_file(&path), AlarmsFile::default());
        assert_eq!(fs::read_to_string(path.with_extension("json.broken")).unwrap(), "{ quebrado");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn save_then_reload_when_changed() {
        let dir = scratch("reload");
        let path = dir.join("alarms.json");
        let mut store = Store { file: AlarmsFile::default(), path: path.clone(), demo: false, stamp: None };
        store.file.set_snooze(20);
        store.save();
        assert!(!store.reload_if_changed());

        // Outro processo (o shell) grava; o app ainda guarda o carimbo antigo.
        write_atomic(&path, r#"{"version": 1, "snooze_minutes": 5, "alarms": []}"#).unwrap();
        store.stamp = None;
        assert!(store.reload_if_changed());
        assert_eq!(store.file.snooze_minutes, 5);
        assert!(!store.reload_if_changed());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn demo_store_never_touches_the_disk() {
        let dir = scratch("demo");
        let path = dir.join("alarms.json");
        let mut store = Store { file: demo_file(), path: path.clone(), demo: true, stamp: None };
        store.save();
        assert!(!path.exists());
        assert!(!store.reload_if_changed());
        assert!(!store.file.alarms.is_empty());
    }
}

#[derive(Default)]
pub struct Store {
    pub file: AlarmsFile,
    path: PathBuf,
    /// MOSAIC_ALARMS_DEMO=1: alarmes inventados, nada é lido nem gravado.
    demo: bool,
    /// Data de modificação do arquivo da última leitura ou escrita nossa.
    stamp: Option<SystemTime>,
}

impl Store {
    pub fn open() -> Self {
        let demo = std::env::var("MOSAIC_ALARMS_DEMO").as_deref() == Ok("1");
        let path = build_config_path(std::env::var("XDG_CONFIG_HOME").ok(), std::env::var("HOME").ok());
        if demo {
            return Self { file: demo_file(), path, demo, stamp: None };
        }
        let stamp = modified(&path);
        Self { file: read_file(&path), path, demo, stamp }
    }

    pub fn save(&mut self) {
        if self.demo {
            return;
        }
        let Ok(text) = serialize_alarms_file(&self.file) else {
            return;
        };
        if write_atomic(&self.path, &text).is_ok() {
            self.stamp = modified(&self.path);
        }
    }

    /// Relê o arquivo se ele mudou desde a última leitura ou escrita nossa.
    /// true quando releu.
    pub fn reload_if_changed(&mut self) -> bool {
        if self.demo {
            return false;
        }
        let stamp = modified(&self.path);
        if stamp == self.stamp {
            return false;
        }
        self.stamp = stamp;
        self.file = read_file(&self.path);
        true
    }
}

/// $XDG_CONFIG_HOME/mosaic/alarms.json, ou ~/.config/mosaic/alarms.json.
pub fn build_config_path(xdg_config_home: Option<String>, home: Option<String>) -> PathBuf {
    xdg_config_home
        .filter(|p| !p.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(home.unwrap_or_default()).join(".config"))
        .join("mosaic")
        .join("alarms.json")
}

/// Grava num temporário ao lado e troca pelo rename, que é atômico no mesmo
/// sistema de arquivos: quem lê vê o arquivo antigo ou o novo, nunca a metade.
pub fn write_atomic(path: &Path, text: &str) -> io::Result<()> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    let tmp = path.with_extension("json.tmp");
    let mut file = fs::File::create(&tmp)?;
    file.write_all(text.as_bytes())?;
    file.sync_all()?;
    fs::rename(&tmp, path)
}

fn read_file(path: &Path) -> AlarmsFile {
    let Ok(text) = fs::read_to_string(path) else {
        return AlarmsFile::default();
    };
    parse_alarms_file(&text).unwrap_or_else(|_| {
        keep_broken_copy(path);
        AlarmsFile::default()
    })
}

/// Um arquivo ilegível é copiado para alarms.json.broken antes de ser
/// sobrescrito na próxima gravação, para não perder o que estava lá.
fn keep_broken_copy(path: &Path) {
    let _ = fs::copy(path, path.with_extension("json.broken"));
}

fn modified(path: &Path) -> Option<SystemTime> {
    fs::metadata(path).and_then(|m| m.modified()).ok()
}

/// Alarmes inventados para as capturas de tela.
fn demo_file() -> AlarmsFile {
    let alarm = |id: &str, hour, minute, days: &[u8], label: &str, enabled| Alarm {
        id: id.to_string(),
        hour,
        minute,
        days: days.to_vec(),
        label: label.to_string(),
        enabled,
        sound: String::new(),
        extra: Default::default(),
    };
    AlarmsFile {
        alarms: vec![
            alarm("d1", 6, 30, &[1, 2, 3, 4, 5], "Trabalho", true),
            alarm("d2", 9, 0, &[0, 6], "Alarme", false),
            alarm("d3", 18, 15, &[1, 3, 5], "Academia", true),
            alarm("d4", 22, 0, &[], "Remédio", true),
        ],
        ..AlarmsFile::default()
    }
}
