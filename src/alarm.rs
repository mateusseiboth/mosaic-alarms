//! O alarms.json, contrato com o shell: o app grava a lista de alarmes, o
//! shell lê e toca cada alarme na hora (mesmo com o app fechado). O formato
//! está descrito no README.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::days::normalize_days;

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const SAMPLE: &str = r#"{
        "version": 1,
        "snooze_minutes": 15,
        "alarms": [
            {"id": "a1", "hour": 7, "minute": 0, "days": [1, 2, 3, 4, 5],
             "label": "Trabalho", "enabled": true, "sound": ""},
            {"id": "a2", "hour": 22, "minute": 30, "days": [],
             "label": "Remédio", "enabled": false, "sound": "/usr/share/sounds/x.oga"}
        ]
    }"#;

    fn alarm(id: &str, hour: u32, minute: u32) -> Alarm {
        Alarm {
            id: id.to_string(),
            hour,
            minute,
            days: Vec::new(),
            label: DEFAULT_LABEL.to_string(),
            enabled: true,
            sound: String::new(),
            extra: Map::new(),
        }
    }

    fn input(id: &str, hour: u32, minute: u32) -> AlarmInput {
        AlarmInput { id: id.to_string(), hour, minute, days: Vec::new(), label: String::new(), sound: String::new() }
    }

    #[test]
    fn parses_the_contract() {
        let file = parse_alarms_file(SAMPLE).unwrap();
        assert_eq!(file.version, 1);
        assert_eq!(file.snooze_minutes, 15);
        assert_eq!(file.alarms.len(), 2);
        let first = &file.alarms[0];
        assert_eq!((first.id.as_str(), first.hour, first.minute), ("a1", 7, 0));
        assert_eq!(first.days, vec![1, 2, 3, 4, 5]);
        assert_eq!(first.label, "Trabalho");
        assert!(first.enabled);
        assert_eq!(first.sound, "");
        let second = &file.alarms[1];
        assert!(!second.enabled);
        assert!(second.days.is_empty());
        assert_eq!(second.sound, "/usr/share/sounds/x.oga");
    }

    #[test]
    fn serializes_the_contract() {
        let file = AlarmsFile {
            alarms: vec![Alarm { days: vec![1, 3], ..alarm("a1", 7, 5) }],
            ..AlarmsFile::default()
        };
        let text = serialize_alarms_file(&file).unwrap();
        assert!(text.ends_with('\n'));
        let value: Value = serde_json::from_str(&text).unwrap();
        assert_eq!(
            value,
            json!({
                "version": 1,
                "snooze_minutes": 10,
                "alarms": [{
                    "id": "a1", "hour": 7, "minute": 5, "days": [1, 3],
                    "label": "Alarme", "enabled": true, "sound": ""
                }]
            })
        );
    }

    #[test]
    fn round_trip_keeps_everything() {
        let file = parse_alarms_file(SAMPLE).unwrap();
        let again = parse_alarms_file(&serialize_alarms_file(&file).unwrap()).unwrap();
        assert_eq!(again, file);
    }

    #[test]
    fn missing_fields_get_defaults() {
        assert_eq!(parse_alarms_file("{}").unwrap(), AlarmsFile::default());
        let file = parse_alarms_file(r#"{"alarms": [{"id": "a", "hour": 6, "minute": 5}]}"#).unwrap();
        let only = &file.alarms[0];
        assert!(only.days.is_empty());
        assert_eq!(only.label, "");
        assert!(only.enabled);
        assert_eq!(only.sound, "");
    }

    #[test]
    fn invalid_snooze_falls_back_to_ten() {
        let file = parse_alarms_file(r#"{"snooze_minutes": 7}"#).unwrap();
        assert_eq!(file.snooze_minutes, DEFAULT_SNOOZE);
    }

    #[test]
    fn version_is_always_written_as_one() {
        assert_eq!(parse_alarms_file(r#"{"version": 3}"#).unwrap().version, FILE_VERSION);
    }

    #[test]
    fn broken_alarms_are_dropped_and_the_rest_kept() {
        let text = r#"{"alarms": [
            {"id": "ok", "hour": 6, "minute": 0},
            {"id": "h", "hour": 24, "minute": 0},
            {"id": "m", "hour": 6, "minute": 60},
            {"id": "", "hour": 6, "minute": 0},
            {"id": "t", "hour": "seis", "minute": 0},
            {"id": "d", "hour": 6, "minute": 0, "days": [300]},
            {"hour": 6, "minute": 0}
        ]}"#;
        let file = parse_alarms_file(text).unwrap();
        let ids: Vec<&str> = file.alarms.iter().map(|a| a.id.as_str()).collect();
        assert_eq!(ids, vec!["ok"]);
    }

    #[test]
    fn days_are_normalized_on_read() {
        let text = r#"{"alarms": [{"id": "a", "hour": 6, "minute": 0, "days": [5, 1, 9, 3, 3]}]}"#;
        assert_eq!(parse_alarms_file(text).unwrap().alarms[0].days, vec![1, 3, 5]);
    }

    #[test]
    fn unknown_fields_survive_a_rewrite() {
        let text = r#"{"shell": {"x": 1}, "alarms": [{"id": "a", "hour": 6, "minute": 0, "last_fired": 123}]}"#;
        let file = parse_alarms_file(text).unwrap();
        let value: Value = serde_json::from_str(&serialize_alarms_file(&file).unwrap()).unwrap();
        assert_eq!(value["shell"], json!({"x": 1}));
        assert_eq!(value["alarms"][0]["last_fired"], json!(123));
        assert_eq!(value["version"], json!(1));
    }

    #[test]
    fn invalid_json_is_an_error() {
        assert!(parse_alarms_file("{").is_err());
        assert!(parse_alarms_file("nada").is_err());
        assert!(parse_alarms_file("").is_err());
    }

    #[test]
    fn upsert_replaces_or_appends() {
        let mut file = AlarmsFile::default();
        file.upsert(alarm("a", 6, 0));
        file.upsert(alarm("b", 7, 0));
        file.upsert(alarm("a", 8, 15));
        assert_eq!(file.alarms.len(), 2);
        assert_eq!(file.find("a").map(|a| (a.hour, a.minute)), Some((8, 15)));
        assert_eq!(file.alarms[0].id, "a");
    }

    #[test]
    fn remove_by_ids() {
        let mut file = AlarmsFile::default();
        ["a", "b", "c"].iter().for_each(|id| file.upsert(alarm(id, 6, 0)));
        file.remove(&["a".to_string(), "c".to_string(), "x".to_string()]);
        let ids: Vec<&str> = file.alarms.iter().map(|a| a.id.as_str()).collect();
        assert_eq!(ids, vec!["b"]);
    }

    #[test]
    fn set_enabled() {
        let mut file = AlarmsFile::default();
        file.upsert(alarm("a", 6, 0));
        assert_eq!(file.set_enabled("a", false).map(|a| a.enabled), Some(false));
        assert!(!file.find("a").unwrap().enabled);
        assert!(file.set_enabled("x", true).is_none());
    }

    #[test]
    fn snooze_accepts_only_the_options() {
        let mut file = AlarmsFile::default();
        assert!(file.set_snooze(20));
        assert_eq!(file.snooze_minutes, 20);
        assert!(!file.set_snooze(7));
        assert_eq!(file.snooze_minutes, 20);
        assert!(SNOOZE_OPTIONS.iter().all(|m| is_valid_snooze(*m)));
    }

    #[test]
    fn saving_a_new_alarm() {
        let saved = apply_input(None, AlarmInput { days: vec![5, 1, 1], ..input("", 6, 45) }, "id1".to_string());
        assert_eq!(saved.id, "id1");
        assert_eq!((saved.hour, saved.minute), (6, 45));
        assert_eq!(saved.days, vec![1, 5]);
        assert_eq!(saved.label, DEFAULT_LABEL);
        assert!(saved.enabled);
        assert!(saved.extra.is_empty());
    }

    #[test]
    fn saving_an_existing_alarm_turns_it_on_and_keeps_shell_fields() {
        let mut existing = Alarm { enabled: false, ..alarm("a", 6, 0) };
        existing.extra.insert("last_fired".to_string(), json!(123));
        let changed = AlarmInput { label: "  Academia ".to_string(), sound: "/s.oga".to_string(), ..input("a", 7, 0) };
        let saved = apply_input(Some(&existing), changed, "a".to_string());
        assert!(saved.enabled);
        assert_eq!(saved.label, "Academia");
        assert_eq!(saved.sound, "/s.oga");
        assert_eq!(saved.extra.get("last_fired"), Some(&json!(123)));
    }

    #[test]
    fn input_ignores_the_list_fields() {
        let text = r#"{"id": "a", "hour": 6, "minute": 0, "time_text": "06:00", "days_text": "uma vez"}"#;
        let parsed: AlarmInput = serde_json::from_str(text).unwrap();
        assert_eq!(parsed, input("a", 6, 0));
    }

    #[test]
    fn new_ids_do_not_collide() {
        let mut file = AlarmsFile::default();
        assert_eq!(build_alarm_id(255, &file), "ff");
        file.upsert(alarm("ff", 6, 0));
        assert_eq!(build_alarm_id(255, &file), "100");
    }
}

pub const FILE_VERSION: u32 = 1;
/// Durações de soneca que a tela de configurações oferece, em minutos.
pub const SNOOZE_OPTIONS: [u32; 5] = [5, 10, 15, 20, 30];
pub const DEFAULT_SNOOZE: u32 = 10;
pub const DEFAULT_LABEL: &str = "Alarme";

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Alarm {
    pub id: String,
    /// 0 a 23, hora local.
    pub hour: u32,
    /// 0 a 59.
    pub minute: u32,
    /// 0 = domingo … 6 = sábado; vazio = uma vez.
    #[serde(default)]
    pub days: Vec<u8>,
    #[serde(default)]
    pub label: String,
    #[serde(default = "enabled_by_default")]
    pub enabled: bool,
    /// Caminho do arquivo de som; vazio = o som padrão do shell.
    #[serde(default)]
    pub sound: String,
    /// Campos que este app não conhece (o shell pode gravar os seus): são
    /// regravados como vieram.
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

impl Alarm {
    pub fn is_valid(&self) -> bool {
        !self.id.is_empty() && self.hour < 24 && self.minute < 60
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct AlarmsFile {
    pub version: u32,
    pub snooze_minutes: u32,
    pub alarms: Vec<Alarm>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

impl Default for AlarmsFile {
    fn default() -> Self {
        Self { version: FILE_VERSION, snooze_minutes: DEFAULT_SNOOZE, alarms: Vec::new(), extra: Map::new() }
    }
}

impl AlarmsFile {
    pub fn find(&self, id: &str) -> Option<&Alarm> {
        self.alarms.iter().find(|a| a.id == id)
    }

    pub fn upsert(&mut self, alarm: Alarm) {
        match self.alarms.iter_mut().find(|a| a.id == alarm.id) {
            Some(slot) => *slot = alarm,
            None => self.alarms.push(alarm),
        }
    }

    pub fn remove(&mut self, ids: &[String]) {
        self.alarms.retain(|a| !ids.contains(&a.id));
    }

    /// O alarme alterado, ou None se o id não existe.
    pub fn set_enabled(&mut self, id: &str, enabled: bool) -> Option<&Alarm> {
        let alarm = self.alarms.iter_mut().find(|a| a.id == id)?;
        alarm.enabled = enabled;
        Some(&*alarm)
    }

    /// false (e nada muda) se `minutes` não é uma das SNOOZE_OPTIONS.
    pub fn set_snooze(&mut self, minutes: u32) -> bool {
        if !is_valid_snooze(minutes) {
            return false;
        }
        self.snooze_minutes = minutes;
        true
    }
}

/// O que a tela de edição manda ao salvar. `id` vazio = alarme novo. Campos
/// a mais (os textos prontos da lista) são ignorados.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct AlarmInput {
    #[serde(default)]
    pub id: String,
    pub hour: u32,
    pub minute: u32,
    #[serde(default)]
    pub days: Vec<u8>,
    #[serde(default)]
    pub label: String,
    #[serde(default)]
    pub sound: String,
}

/// Como o arquivo chega do disco: cada alarme ainda cru, para que um alarme
/// estragado não derrube os outros.
#[derive(Deserialize)]
struct RawFile {
    // Lido só para não cair em `extra`; o arquivo é sempre regravado na versão 1.
    #[serde(default, rename = "version")]
    _version: Value,
    #[serde(default = "default_snooze")]
    snooze_minutes: u32,
    #[serde(default)]
    alarms: Vec<Value>,
    #[serde(flatten)]
    extra: Map<String, Value>,
}

fn enabled_by_default() -> bool {
    true
}

fn default_snooze() -> u32 {
    DEFAULT_SNOOZE
}

pub fn is_valid_snooze(minutes: u32) -> bool {
    SNOOZE_OPTIONS.contains(&minutes)
}

pub fn parse_alarms_file(text: &str) -> Result<AlarmsFile, serde_json::Error> {
    let raw: RawFile = serde_json::from_str(text)?;
    Ok(AlarmsFile {
        version: FILE_VERSION,
        snooze_minutes: is_valid_snooze(raw.snooze_minutes).then_some(raw.snooze_minutes).unwrap_or(DEFAULT_SNOOZE),
        alarms: raw.alarms.into_iter().filter_map(parse_alarm).collect(),
        extra: raw.extra,
    })
}

fn parse_alarm(value: Value) -> Option<Alarm> {
    let mut alarm: Alarm = serde_json::from_value(value).ok()?;
    alarm.days = normalize_days(&alarm.days);
    alarm.is_valid().then_some(alarm)
}

/// JSON indentado, com quebra de linha no fim.
pub fn serialize_alarms_file(file: &AlarmsFile) -> Result<String, serde_json::Error> {
    serde_json::to_string_pretty(file).map(|text| text + "\n")
}

/// O alarme como fica depois de salvo na tela de edição. Salvar liga o
/// alarme, como no Windows Phone; os campos que o shell gravou continuam.
pub fn apply_input(existing: Option<&Alarm>, input: AlarmInput, id: String) -> Alarm {
    Alarm {
        id,
        hour: input.hour,
        minute: input.minute,
        days: normalize_days(&input.days),
        label: build_label(&input.label),
        enabled: true,
        sound: input.sound,
        extra: existing.map(|a| a.extra.clone()).unwrap_or_default(),
    }
}

fn build_label(label: &str) -> String {
    let label = label.trim();
    match label.is_empty() {
        true => DEFAULT_LABEL.to_string(),
        false => label.to_string(),
    }
}

/// Um id que ainda não está no arquivo, em hexadecimal a partir de `seed`
/// (o app usa o relógio em nanossegundos).
pub fn build_alarm_id(seed: u128, file: &AlarmsFile) -> String {
    (seed..).map(|n| format!("{n:x}")).find(|id| file.find(id).is_none()).unwrap_or_default()
}
