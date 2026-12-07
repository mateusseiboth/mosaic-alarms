//! Quando um alarme toca: os minutos até o próximo disparo a partir de
//! "agora" e o texto "toca em 7 horas e 12 minutos" do aviso ao salvar.
//! O shell faz a mesma conta para saber quando tocar (ver o README).

use crate::alarm::Alarm;

#[cfg(test)]
mod tests {
    use super::*;

    const SUNDAY: u8 = 0;
    const MONDAY: u8 = 1;
    const WEDNESDAY: u8 = 3;
    const FRIDAY: u8 = 5;
    const SATURDAY: u8 = 6;
    const WEEKDAYS: [u8; 5] = [1, 2, 3, 4, 5];

    fn at(weekday: u8, hour: u32, minute: u32) -> Moment {
        Moment { weekday, hour, minute }
    }

    #[test]
    fn one_time_later_today() {
        assert_eq!(minutes_until(10, 30, &[], at(MONDAY, 10, 0)), Some(30));
        assert_eq!(minutes_until(17, 12, &[], at(MONDAY, 10, 0)), Some(432));
    }

    #[test]
    fn one_time_already_past_rings_tomorrow() {
        assert_eq!(minutes_until(9, 0, &[], at(MONDAY, 10, 0)), Some(23 * 60));
    }

    #[test]
    fn the_current_minute_counts_as_past() {
        assert_eq!(minutes_until(10, 0, &[], at(MONDAY, 10, 0)), Some(MINUTES_PER_DAY));
    }

    #[test]
    fn weekdays_from_friday_night_ring_on_monday() {
        assert_eq!(minutes_until(7, 0, &WEEKDAYS, at(FRIDAY, 22, 0)), Some(2 * MINUTES_PER_DAY + 9 * 60));
    }

    #[test]
    fn weekdays_later_today() {
        assert_eq!(minutes_until(7, 0, &WEEKDAYS, at(WEDNESDAY, 6, 0)), Some(60));
    }

    #[test]
    fn only_today_already_past_waits_a_week() {
        assert_eq!(minutes_until(7, 0, &[WEDNESDAY], at(WEDNESDAY, 8, 0)), Some(7 * MINUTES_PER_DAY - 60));
        assert_eq!(minutes_until(7, 0, &[WEDNESDAY], at(WEDNESDAY, 7, 0)), Some(7 * MINUTES_PER_DAY));
    }

    #[test]
    fn saturday_night_to_sunday_morning() {
        assert_eq!(minutes_until(6, 0, &[SUNDAY], at(SATURDAY, 23, 0)), Some(7 * 60));
    }

    #[test]
    fn invalid_days_never_ring() {
        assert_eq!(minutes_until(6, 0, &[9], at(MONDAY, 5, 0)), None);
    }

    #[test]
    fn disabled_alarm_has_no_next_fire() {
        let mut alarm = Alarm {
            id: "a".to_string(),
            hour: 7,
            minute: 0,
            days: vec![],
            label: String::new(),
            enabled: true,
            sound: String::new(),
            extra: Default::default(),
        };
        assert_eq!(next_fire(&alarm, at(MONDAY, 6, 0)), Some(60));
        alarm.enabled = false;
        assert_eq!(next_fire(&alarm, at(MONDAY, 6, 0)), None);
    }

    #[test]
    fn countdown_text() {
        assert_eq!(format_countdown(432), "toca em 7 horas e 12 minutos");
        assert_eq!(format_countdown(1), "toca em 1 minuto");
        assert_eq!(format_countdown(2), "toca em 2 minutos");
        assert_eq!(format_countdown(60), "toca em 1 hora");
        assert_eq!(format_countdown(61), "toca em 1 hora e 1 minuto");
        assert_eq!(format_countdown(MINUTES_PER_DAY), "toca em 1 dia");
        assert_eq!(format_countdown(MINUTES_PER_DAY + 60), "toca em 1 dia e 1 hora");
        assert_eq!(format_countdown(MINUTES_PER_DAY + 61), "toca em 1 dia, 1 hora e 1 minuto");
        assert_eq!(format_countdown(2 * MINUTES_PER_DAY + 9 * 60), "toca em 2 dias e 9 horas");
        assert_eq!(format_countdown(MINUTES_PER_DAY + 5), "toca em 1 dia e 5 minutos");
        assert_eq!(format_countdown(7 * MINUTES_PER_DAY), "toca em 7 dias");
        assert_eq!(format_countdown(0), "toca em menos de 1 minuto");
    }
}

pub const MINUTES_PER_DAY: u32 = 24 * 60;

/// Um instante no relógio local, com precisão de minuto.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Moment {
    /// 0 = domingo … 6 = sábado.
    pub weekday: u8,
    pub hour: u32,
    pub minute: u32,
}

impl Moment {
    pub fn now() -> Self {
        use chrono::{Datelike, Timelike};
        let now = chrono::Local::now();
        Self {
            weekday: now.weekday().num_days_from_sunday() as u8,
            hour: now.hour(),
            minute: now.minute(),
        }
    }
}

/// Minutos até o próximo disparo de um alarme às `hour:minute` nos `days`
/// (vazio = uma vez: hoje se ainda não passou, senão amanhã). O minuto atual
/// já conta como passado, então o resultado vai de 1 a 7 × 1440. None quando
/// `days` só tem dias inválidos.
pub fn minutes_until(hour: u32, minute: u32, days: &[u8], now: Moment) -> Option<u32> {
    let target = i64::from(hour * 60 + minute);
    let current = i64::from(now.hour * 60 + now.minute);
    (0..=7u32).find_map(|offset| {
        let delta = i64::from(offset * MINUTES_PER_DAY) + target - current;
        let weekday = ((u32::from(now.weekday) + offset) % 7) as u8;
        let rings = days.is_empty() || days.contains(&weekday);
        (delta > 0 && rings).then_some(delta as u32)
    })
}

/// Minutos até o alarme tocar; None se está desligado.
pub fn next_fire(alarm: &Alarm, now: Moment) -> Option<u32> {
    if !alarm.enabled {
        return None;
    }
    minutes_until(alarm.hour, alarm.minute, &alarm.days, now)
}

/// O aviso que o Windows Phone mostra ao salvar: "toca em 7 horas e 12 minutos".
pub fn format_countdown(minutes: u32) -> String {
    let parts: Vec<String> = [
        (minutes / MINUTES_PER_DAY, "dia", "dias"),
        (minutes % MINUTES_PER_DAY / 60, "hora", "horas"),
        (minutes % 60, "minuto", "minutos"),
    ]
    .into_iter()
    .filter(|(count, _, _)| *count > 0)
    .map(|(count, one, many)| format!("{count} {}", plural(count, one, many)))
    .collect();
    format!("toca em {}", join_parts(&parts))
}

fn plural<'a>(count: u32, one: &'a str, many: &'a str) -> &'a str {
    match count {
        1 => one,
        _ => many,
    }
}

/// "a", "a e b", "a, b e c".
fn join_parts(parts: &[String]) -> String {
    match parts {
        [] => "menos de 1 minuto".to_string(),
        [only] => only.clone(),
        [init @ .., last] => format!("{} e {last}", init.join(", ")),
    }
}
