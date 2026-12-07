use cxx_qt_build::{CxxQtBuilder, QmlFile, QmlModule};

fn main() {
    let files = [
        "qml/Main.qml",
        "qml/AlarmsPage.qml",
        "qml/AlarmEditPage.qml",
        "qml/AlarmSettingsPage.qml",
        "qml/TimePicker.qml",
        "qml/ListPicker.qml",
        "qml/SnoozePicker.qml",
        "qml/PickerField.qml",
        "qml/Toast.qml",
    ]
    .map(QmlFile::from);
    CxxQtBuilder::new_qml_module(QmlModule::new("Mosaic.Alarms").qml_files(files))
        .qt_module("Quick")
        .include_dir("include")
        .file("src/bridge.rs")
        .build();
}
