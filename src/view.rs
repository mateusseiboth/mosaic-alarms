//! Os alarmes como a lista do QML os mostra: em ordem de hora, com a hora e
//! o resumo dos dias já em texto.

use serde::Serialize;

use crate::alarm::Alarm;
use crate::days::format_days;

#[cfg(test)]
mod tests {
    use super::*;

    fn alarm(id: &str, hour: u32, minute: u32, days: Vec<u8>) -> Alarm {
        Alarm {
            id: id.to_string(),
            hour,
            minute,
            days,
            label: "Alarme".to_string(),
            enabled: true,
            sound: String::new(),
            extra: Default::default(),
        }
    }

    #[test]
    fn time_has_two_digits() {
        assert_eq!(format_time(7, 5), "07:05");
        assert_eq!(format_time(0, 0), "00:00");
        assert_eq!(format_time(23, 59), "23:59");
    }

    #[test]
    fn views_are_sorted_by_time_with_texts() {
        let views = build_alarm_views(&[
            alarm("b", 22, 0, vec![]),
            alarm("a", 6, 30, vec![1, 2, 3, 4, 5]),
            alarm("c", 6, 5, vec![1, 3, 5]),
        ]);
        let ids: Vec<&str> = views.iter().map(|v| v.id.as_str()).collect();
        assert_eq!(ids, vec!["c", "a", "b"]);
        assert_eq!(views[0].time_text, "06:05");
        assert_eq!(views[0].days_text, "seg, qua, sex");
        assert_eq!(views[1].days_text, "dias úteis");
        assert_eq!(views[2].days_text, "uma vez");
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct AlarmView {
    pub id: String,
    pub hour: u32,
    pub minute: u32,
    pub days: Vec<u8>,
    pub label: String,
    pub enabled: bool,
    pub sound: String,
    /// "07:05".
    pub time_text: String,
    /// "dias úteis", "seg, qua, sex"…
    pub days_text: String,
}

pub fn format_time(hour: u32, minute: u32) -> String {
    format!("{hour:02}:{minute:02}")
}

pub fn build_alarm_views(alarms: &[Alarm]) -> Vec<AlarmView> {
    let mut views: Vec<AlarmView> = alarms.iter().map(build_alarm_view).collect();
    views.sort_by(|a, b| (a.hour, a.minute, &a.id).cmp(&(b.hour, b.minute, &b.id)));
    views
}

fn build_alarm_view(alarm: &Alarm) -> AlarmView {
    AlarmView {
        id: alarm.id.clone(),
        hour: alarm.hour,
        minute: alarm.minute,
        days: alarm.days.clone(),
        label: alarm.label.clone(),
        enabled: alarm.enabled,
        sound: alarm.sound.clone(),
        time_text: format_time(alarm.hour, alarm.minute),
        days_text: format_days(&alarm.days),
    }
}
