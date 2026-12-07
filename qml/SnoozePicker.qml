import QtQuick

// Lista das durações de soneca, usada na edição e nas configurações.
ChoicePicker {
    id: picker

    // As mesmas de SNOOZE_OPTIONS em src/alarm.rs.
    readonly property var options: [5, 10, 15, 20, 30]

    signal chosen(int minutes)

    function formatMinutes(minutes) {
        return minutes + " minutos"
    }

    function openAt(minutes) {
        open([options.indexOf(minutes)])
    }

    title: "soneca"
    model: options.map(m => formatMinutes(m))
    onAccepted: (indices) => chosen(options[indices[0]])
}
