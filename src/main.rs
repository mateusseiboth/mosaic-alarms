mod alarm;
mod bridge;
mod days;
mod schedule;
mod sounds;
mod store;
mod view;

use cxx_qt_lib::{QGuiApplication, QQmlApplicationEngine, QString, QUrl};

fn main() {
    // Deixa o Theme compartilhado reler ~/.config/mosaic/theme.ini (cor de destaque ao vivo).
    // SAFETY: definido antes de qualquer outra thread começar.
    unsafe { std::env::set_var("QML_XHR_ALLOW_FILE_READ", "1") };
    let mut app = QGuiApplication::new();
    let mut engine = QQmlApplicationEngine::new();

    if let Some(app) = app.as_mut() {
        app.set_application_name(&QString::from("mosaic-alarms"));
    }
    bridge::qobject::set_desktop_file_name(&QString::from("org.mosaic.Alarms"));
    if let Some(mut engine) = engine.as_mut() {
        engine.as_mut().add_import_path(&QString::from(controls_path().as_str()));
        engine.load(&QUrl::from("qrc:/qt/qml/Mosaic/Alarms/qml/Main.qml"));
    }
    if let Some(app) = app.as_mut() {
        std::process::exit(app.exec());
    }
}

/// Onde está o módulo QML compartilhado `Mosaic.Controls`: $MOSAIC_QML_PATH,
/// um checkout do mosaic-controls ao lado deste (desenvolvimento) ou a
/// cópia instalada.
fn controls_path() -> String {
    if let Ok(p) = std::env::var("MOSAIC_QML_PATH") {
        return p;
    }
    let dev = concat!(env!("CARGO_MANIFEST_DIR"), "/../mosaic-controls/qml");
    if std::path::Path::new(dev).join("Mosaic/Controls/qmldir").exists() {
        return dev.to_string();
    }
    "/usr/share/mosaic/qml".to_string()
}
