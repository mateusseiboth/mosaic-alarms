//! Elemento QML `AlarmClock`: a lista de alarmes e os sons como JSON, a
//! duração da soneca, e as ações das telas (salvar, excluir, ligar e
//! desligar). Cada mudança regrava o alarms.json que o shell lê.

#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;

        include!("app_id.h");
        fn set_desktop_file_name(name: &QString);
    }

    #[auto_cxx_name]
    extern "RustQt" {
        #[qobject]
        #[qml_element]
        /// Os alarmes em ordem de hora: os campos do alarms.json mais
        /// `time_text` ("07:05") e `days_text` ("dias úteis").
        #[qproperty(QString, alarms_json)]
        /// Sons para escolher, `[{path, name}]`; o primeiro é o padrão (path "").
        #[qproperty(QString, sounds_json)]
        #[qproperty(i32, snooze_minutes)]
        type AlarmClock = super::AlarmClockRust;

        /// Salva o alarme da tela de edição: `{id, hour, minute, days, label,
        /// sound}`, id vazio para um novo. Salvar liga o alarme.
        #[qinvokable]
        fn save_alarm(self: Pin<&mut AlarmClock>, json: &QString);
        /// Exclui os alarmes de um array JSON de ids.
        #[qinvokable]
        fn delete_alarms(self: Pin<&mut AlarmClock>, ids_json: &QString);
        #[qinvokable]
        fn set_alarm_enabled(self: Pin<&mut AlarmClock>, id: &QString, enabled: bool);
        /// 5, 10, 15, 20 ou 30; outro valor é ignorado.
        #[qinvokable]
        fn update_snooze(self: Pin<&mut AlarmClock>, minutes: i32);
        /// Relê o alarms.json se o shell o alterou.
        #[qinvokable]
        fn reload(self: Pin<&mut AlarmClock>);
        /// Resumo de um array JSON de dias, para a tela de edição.
        #[qinvokable]
        fn days_text(self: &AlarmClock, days_json: &QString) -> QString;

        /// Um alarme foi ligado: `message` é "toca em 7 horas e 12 minutos".
        #[qsignal]
        fn scheduled(self: Pin<&mut AlarmClock>, message: &QString);
    }

    impl cxx_qt::Initialize for AlarmClock {}
}

use core::pin::Pin;
use std::time::{SystemTime, UNIX_EPOCH};

use cxx_qt::CxxQtType;
use cxx_qt_lib::QString;

use crate::alarm::{Alarm, AlarmInput, apply_input, build_alarm_id};
use crate::days::format_days;
use crate::schedule::{Moment, format_countdown, next_fire};
use crate::sounds::find_sounds;
use crate::store::Store;
use crate::view::build_alarm_views;

#[derive(Default)]
pub struct AlarmClockRust {
    alarms_json: QString,
    sounds_json: QString,
    snooze_minutes: i32,
    store: Store,
}

impl cxx_qt::Initialize for qobject::AlarmClock {
    fn initialize(mut self: Pin<&mut Self>) {
        self.as_mut().rust_mut().store = Store::open();
        let sounds = serde_json::to_string(&find_sounds()).unwrap_or_else(|_| "[]".into());
        self.as_mut().set_sounds_json(QString::from(&sounds));
        self.publish();
    }
}

fn now_nanos() -> u128 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0)
}

impl qobject::AlarmClock {
    fn publish(mut self: Pin<&mut Self>) {
        let views = build_alarm_views(&self.store.file.alarms);
        let json = serde_json::to_string(&views).unwrap_or_else(|_| "[]".into());
        let snooze = i32::try_from(self.store.file.snooze_minutes).unwrap_or_default();
        self.as_mut().set_alarms_json(QString::from(&json));
        self.as_mut().set_snooze_minutes(snooze);
    }

    /// Avisa quando o alarme vai tocar (só se está ligado).
    fn announce(self: Pin<&mut Self>, alarm: &Alarm) {
        let Some(minutes) = next_fire(alarm, Moment::now()) else {
            return;
        };
        self.scheduled(&QString::from(&format_countdown(minutes)));
    }

    fn save_alarm(mut self: Pin<&mut Self>, json: &QString) {
        let Ok(input) = serde_json::from_str::<AlarmInput>(&json.to_string()) else {
            return;
        };
        let alarm = {
            let mut r = self.as_mut().rust_mut();
            let existing = r.store.file.find(&input.id).cloned();
            let id = existing.as_ref().map(|a| a.id.clone()).unwrap_or_else(|| build_alarm_id(now_nanos(), &r.store.file));
            let alarm = apply_input(existing.as_ref(), input, id);
            if !alarm.is_valid() {
                return;
            }
            r.store.file.upsert(alarm.clone());
            r.store.save();
            alarm
        };
        self.as_mut().publish();
        self.announce(&alarm);
    }

    fn delete_alarms(mut self: Pin<&mut Self>, ids_json: &QString) {
        let Ok(ids) = serde_json::from_str::<Vec<String>>(&ids_json.to_string()) else {
            return;
        };
        {
            let mut r = self.as_mut().rust_mut();
            r.store.file.remove(&ids);
            r.store.save();
        }
        self.publish();
    }

    fn set_alarm_enabled(mut self: Pin<&mut Self>, id: &QString, enabled: bool) {
        let alarm = {
            let mut r = self.as_mut().rust_mut();
            let Some(alarm) = r.store.file.set_enabled(&id.to_string(), enabled).cloned() else {
                return;
            };
            r.store.save();
            alarm
        };
        self.as_mut().publish();
        self.announce(&alarm);
    }

    fn update_snooze(mut self: Pin<&mut Self>, minutes: i32) {
        let Ok(minutes) = u32::try_from(minutes) else {
            return;
        };
        {
            let mut r = self.as_mut().rust_mut();
            if !r.store.file.set_snooze(minutes) {
                return;
            }
            r.store.save();
        }
        self.publish();
    }

    fn reload(mut self: Pin<&mut Self>) {
        if !self.as_mut().rust_mut().store.reload_if_changed() {
            return;
        }
        self.publish();
    }

    fn days_text(&self, days_json: &QString) -> QString {
        let days: Vec<u8> = serde_json::from_str(&days_json.to_string()).unwrap_or_default();
        QString::from(&format_days(&days))
    }
}
