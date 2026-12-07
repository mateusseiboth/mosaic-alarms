import QtQuick
import Mosaic.Controls

// ALARMES / configurações: a duração da soneca, que vale para todos os alarmes.
Page {
    id: page

    property var clock
    readonly property int snooze: clock ? clock.snoozeMinutes : 10

    Rectangle { anchors.fill: parent; color: Theme.background }

    Label {
        id: title
        x: Theme.pageMargin
        y: Theme.margin
        text: "Alarmes"
        textStyle: "title"
    }
    Label {
        id: pageHeader
        x: Theme.pageMargin - 2
        anchors.top: title.bottom
        anchors.topMargin: -4
        text: "configurações"
        textStyle: "huge"
    }

    PickerField {
        x: Theme.pageMargin
        width: parent.width - Theme.pageMargin * 2
        anchors.top: pageHeader.bottom
        anchors.topMargin: Theme.margin * 2
        header: "duração da soneca"
        value: snoozePicker.formatMinutes(page.snooze)
        onClicked: snoozePicker.openAt(page.snooze)
    }

    SnoozePicker {
        id: snoozePicker
        title: "duração da soneca"
        onChosen: (minutes) => page.clock.updateSnooze(minutes)
    }
}
