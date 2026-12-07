# mosaic-alarms

The Alarms app of **Mosaic**, a Linux phone shell with the look of Windows Phone 8.1 / 10 Mobile: the "ALARMES" list, the edit page with the full-screen time and list pickers, and the snooze setting.

The app only edits the alarm list. Ringing is done by **mosaic-shell**, full screen and even when this app is closed; the two talk through one JSON file, described below.

Screenshots: `MOSAIC_ALARMS_DEMO=1 cargo run -- --screenshots=docs/screenshots` saves the list, the edit page, the time picker, the day picker and the "toca em…" toast (none are committed yet).

| Alarmes | Editar | Hora | Aviso |
|---|---|---|---|
| ![Alarmes](docs/screenshots/alarms.png) | ![Editar](docs/screenshots/edit.png) | ![Hora](docs/screenshots/time.png) | ![Aviso](docs/screenshots/toast.png) |

(Screenshots use demo data: `MOSAIC_ALARMS_DEMO=1 cargo run -- --screenshots=docs/screenshots`.)

## What works

- List of alarms sorted by time: the time large in the light font, the name and the days below ("dias úteis", "todos os dias", "fins de semana", "seg, qua, sex", "uma vez"), and a toggle switch on the right. Disabled alarms are dimmed.
- Tap an alarm to edit it. AppBar: "novo" and "selecionar" (check boxes appear, rows slide right, "excluir" deletes the checked ones; Back leaves selection). Menu: "configurações" with the snooze length (5, 10, 15, 20 or 30 minutes).
- Edit page ("novo alarme" / "editar alarme"): "hora" opens the Windows Phone time picker (looping columns of squares, the chosen one in the accent colour, "concluído" / "cancelar"); "repetir" opens a multi-select list of the days; "som" lists the alarm sounds installed on the system; "soneca"; "nome". AppBar: "salvar", "excluir", "cancelar".
- Saving (or switching an alarm on) shows a toast at the top: "toca em 7 horas e 12 minutos".
- The list follows changes the shell makes to the file (for example a one-time alarm switched off after it rang).

Sounds come from `/usr/share/sounds/freedesktop/stereo` (alarm-clock-elapsed, bell, phone-incoming-call), `/usr/share/sounds/gnome/default/alarms`, `/usr/share/mosaic/sounds/alarms` and `~/.local/share/mosaic/sounds/alarms`. No Microsoft sounds are bundled. The first entry, "Padrão", saves an empty `sound` and lets the shell pick.

## The `alarms.json` contract

Path: `$XDG_CONFIG_HOME/mosaic/alarms.json`, that is `~/.config/mosaic/alarms.json` by default.

```json
{
  "version": 1,
  "snooze_minutes": 10,
  "alarms": [
    {
      "id": "18a3f0c2b4d5e6f7",
      "hour": 6,
      "minute": 30,
      "days": [1, 2, 3, 4, 5],
      "label": "Trabalho",
      "enabled": true,
      "sound": ""
    }
  ]
}
```

| Field | Meaning |
|---|---|
| `version` | Always `1` for this format. |
| `snooze_minutes` | Snooze length for every alarm: 5, 10, 15, 20 or 30. Anything else reads as 10. |
| `alarms[].id` | Unique, non-empty string (the app uses the clock in nanoseconds, in hex). |
| `alarms[].hour` | 0–23, local time. |
| `alarms[].minute` | 0–59. |
| `alarms[].days` | Weekdays it repeats on, `0` = Sunday … `6` = Saturday, sorted, no repeats. Empty = rings once. |
| `alarms[].label` | Name shown in the list and when it rings ("Alarme" when the user leaves it blank). |
| `alarms[].enabled` | Ring or not. Missing = `true`. |
| `alarms[].sound` | Absolute path of an audio file, or `""` for the shell's default sound. |

Rules for both sides:

- **Atomic writes.** Write `alarms.json.tmp` in the same folder, `fsync`, then `rename` it over `alarms.json`. Readers never see half a file.
- **Read before you write, keep what you don't know.** Re-read the file right before changing it and write back unknown keys untouched (the app keeps them, both at the top level and inside each alarm), so the shell may add its own fields, such as `"last_fired"`.
- **Be lenient when reading.** Missing file = no alarms and 10-minute snooze. An alarm entry with a missing or empty `id`, an out-of-range `hour` / `minute` or a wrong type is skipped; days outside 0–6 are ignored. A file that is not valid JSON is copied by the app to `alarms.json.broken` before it is overwritten.
- **Watching.** While open, the app checks the file's modification time every 3 seconds and reloads it when it changed. The shell should watch the file too (inotify on the folder, because of the rename).

What the shell is expected to do (not implemented here):

- Ring every `enabled` alarm at its next fire time, full screen, with `label` and `sound`.
- Snooze: ring again `snooze_minutes` later. The snoozed state lives in the shell, not in the file.
- After a one-time alarm (`days` empty) rings, write it back with `"enabled": false` (that is what Windows Phone does; the app shows it switched off).
- Wake the device for an alarm (an RTC wake alarm or `CLOCK_REALTIME_ALARM` timer) if it may be suspended.

### Next fire time

All in local time, with minute precision:

```
target  = hour * 60 + minute
current = now.hour * 60 + now.minute            # seconds ignored
for offset in 0..=7:
    weekday = (now.weekday + offset) % 7        # 0 = Sunday
    delta   = offset * 1440 + target - current
    if delta > 0 and (days is empty or weekday in days):
        next fire = today + offset days, at hour:minute local time
        stop
```

- The current minute counts as already past: an alarm for 07:00 saved at 07:00:30 rings tomorrow (one-time or daily) or in 7 days (only today's weekday).
- One-time alarms (`days` empty) ring today if the time is still ahead, otherwise tomorrow.
- Build the moment from the calendar date plus `offset` days at `hour:minute` in the local time zone, rather than adding `delta` minutes to a timestamp, so daylight-saving changes don't shift the alarm. If that local time doesn't exist (spring-forward gap), ring at the first valid minute after it; if it happens twice, ring the first time.

`src/schedule.rs` (`minutes_until`, with unit tests) is the reference implementation; the app uses it for the "toca em…" toast.

## Code

- `src/alarm.rs`: the file model, lenient parsing, serialisation, add / replace / delete / enable, ids.
- `src/days.rs`: day normalisation and the summary text.
- `src/schedule.rs`: next fire time and the "toca em 7 horas e 12 minutos" text.
- `src/store.rs`: path, atomic write, reload on change, demo data.
- `src/sounds.rs`: the sound list.
- `src/bridge.rs`: the `AlarmClock` QML element.
- The time picker and the fields come from mosaic-controls (`TimePicker`, `PickerField`); `qml/ChoicePicker.qml` is the full-screen list with multiple choice used for the repeat days, the sound and the snooze.

Part of Mosaic — see [mosaic-shell](https://github.com/mateusseiboth/mosaic-shell), [mosaic-controls](https://github.com/mateusseiboth/mosaic-controls), [mosaic-settings](https://github.com/mateusseiboth/mosaic-settings) and [mosaic-greeter](https://github.com/mateusseiboth/mosaic-greeter).

## Building

Needs Rust, Qt 6 (Base, Declarative) and [mosaic-controls](https://github.com/mateusseiboth/mosaic-controls) next to this repository:

```sh
git clone https://github.com/mateusseiboth/mosaic-controls
git clone https://github.com/mateusseiboth/mosaic-alarms
cd mosaic-alarms
cargo test                         # the alarm logic
cargo run                          # edits ~/.config/mosaic/alarms.json
MOSAIC_ALARMS_DEMO=1 cargo run     # made-up alarms, nothing is read or saved
```

Install `target/release/mosaic-alarms` in `PATH` and `dist/org.mosaic.Alarms.desktop` in `/usr/share/applications`.

## Not affiliated with Microsoft

Independent project inspired by the Windows Phone design; not affiliated with or endorsed by Microsoft. Windows Phone is a trademark of Microsoft Corporation.

## License

GPL-3.0-or-later. See [LICENSE](LICENSE).
