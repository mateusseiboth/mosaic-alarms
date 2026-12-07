import QtQuick
import Mosaic.Controls

// NOVO ALARME / EDITAR ALARME: hora, repetir, som, soneca e nome. Cada campo
// abre o seu seletor em tela cheia. Salvar liga o alarme; Voltar descarta.
Page {
    id: page

    property var clock
    // O alarme da lista (campos de AlarmClock.alarmsJson); null = novo.
    property var alarm: null
    readonly property bool isNew: !alarm

    // O que está sendo editado. Um alarme novo começa na hora atual, uma vez.
    property int hour: alarm ? alarm.hour : new Date().getHours()
    property int minute: alarm ? alarm.minute : new Date().getMinutes()
    property var days: alarm ? alarm.days : []
    property string sound: alarm ? alarm.sound : ""
    // A soneca vale para todos os alarmes; só é gravada ao salvar.
    property int snooze: clock ? clock.snoozeMinutes : 10

    readonly property var sounds: clock ? JSON.parse(clock.soundsJson) : []
    // Índice = dia do alarms.json (0 = domingo).
    readonly property var dayNames: [
        "domingo", "segunda-feira", "terça-feira", "quarta-feira", "quinta-feira", "sexta-feira", "sábado"
    ]

    function pad(n) { return n < 10 ? "0" + n : String(n) }

    function findSoundName(path) {
        const found = sounds.find(s => s.path === path)
        if (found) return found.name
        // Arquivo que não está mais entre os sons do sistema.
        return path.split("/").pop()
    }

    function showTimePicker() { timePicker.open(hour, minute) }
    function showRepeatPicker() { repeatPicker.open(days) }
    function showSoundPicker() { soundPicker.open([sounds.findIndex(s => s.path === sound)]) }
    function showSnoozePicker() { snoozePicker.openAt(snooze) }

    function save() {
        clock.saveAlarm(JSON.stringify({
            id: alarm ? alarm.id : "",
            hour: hour,
            minute: minute,
            days: days,
            label: nameBox.text,
            sound: sound
        }))
        if (snooze !== clock.snoozeMinutes) clock.updateSnooze(snooze)
        page.stack.pop()
    }

    function remove() {
        clock.deleteAlarms(JSON.stringify([alarm.id]))
        page.stack.pop()
    }

    Rectangle { anchors.fill: parent; color: Theme.background }

    Label {
        id: title
        x: Theme.pageMargin
        y: Theme.margin
        text: page.isNew ? "novo alarme" : "editar alarme"
        textStyle: "title"
    }

    Flickable {
        anchors {
            top: title.bottom; topMargin: Theme.margin * 2
            left: parent.left; right: parent.right
            bottom: parent.bottom; bottomMargin: 64.8
        }
        clip: true
        contentHeight: fields.height + Theme.margin * 2
        boundsBehavior: Flickable.StopAtBounds

        Column {
            id: fields
            x: Theme.pageMargin
            width: parent.width - Theme.pageMargin * 2
            spacing: Theme.margin * 2

            PickerField {
                width: parent.width
                header: "hora"
                value: page.pad(page.hour) + ":" + page.pad(page.minute)
                onClicked: page.showTimePicker()
            }
            PickerField {
                width: parent.width
                header: "repetir"
                value: page.clock ? page.clock.daysText(JSON.stringify(page.days)) : ""
                onClicked: page.showRepeatPicker()
            }
            PickerField {
                width: parent.width
                header: "som"
                value: page.findSoundName(page.sound)
                onClicked: page.showSoundPicker()
            }
            PickerField {
                width: parent.width
                header: "soneca"
                value: snoozePicker.formatMinutes(page.snooze)
                onClicked: page.showSnoozePicker()
            }
            TextBox {
                id: nameBox
                width: parent.width
                header: "nome"
                text: page.alarm ? page.alarm.label : "Alarme"
            }
        }
    }

    AppBar {
        buttons: [
            AppBarButton { icon: "save"; text: "salvar"; onClicked: page.save() },
            AppBarButton { icon: "delete"; text: "excluir"; enabled: !page.isNew; onClicked: page.remove() },
            AppBarButton { icon: "dismiss"; text: "cancelar"; onClicked: page.stack.pop() }
        ]
    }

    TimePicker {
        id: timePicker
        onAccepted: (hour, minute) => {
            page.hour = hour
            page.minute = minute
        }
    }

    ListPicker {
        id: repeatPicker
        title: "repetir"
        model: page.dayNames
        multiSelect: true
        onAccepted: (indices) => page.days = indices
    }

    ListPicker {
        id: soundPicker
        title: "som"
        model: page.sounds.map(s => s.name)
        onAccepted: (indices) => page.sound = page.sounds[indices[0]].path
    }

    SnoozePicker {
        id: snoozePicker
        onChosen: (minutes) => page.snooze = minutes
    }
}
