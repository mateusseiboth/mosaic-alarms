import QtQuick
import Mosaic.Controls

// Aviso no alto da tela na cor de destaque, como as notificações do Windows
// Phone: ícone, título em negrito e a mensagem, em branco nos dois temas.
// Some sozinho; tocar fecha.
Rectangle {
    id: toast

    property string icon: "clock_alarm"
    property string title
    property string message
    property bool shown: false

    function show(title, message) {
        toast.title = title
        toast.message = message
        shown = true
        hideTimer.restart()
    }

    width: parent ? parent.width : 0
    height: 54
    y: shown ? 0 : -height
    z: 1000
    visible: y > -height
    color: Theme.accent
    Behavior on y { NumberAnimation { duration: Theme.durationNormal; easing.type: Easing.OutCubic } }

    Icon {
        id: glyph
        x: Theme.pageMargin
        anchors.verticalCenter: parent.verticalCenter
        name: toast.icon
        size: 22
        color: "#ffffff"
    }

    Text {
        id: titleText
        anchors { left: glyph.right; leftMargin: Theme.margin; verticalCenter: parent.verticalCenter }
        text: toast.title
        color: "#ffffff"
        font.family: Theme.fontFamily
        font.pixelSize: Theme.fontSmall
        font.weight: Font.DemiBold
    }

    Text {
        anchors {
            left: titleText.right; leftMargin: Theme.margin
            right: parent.right; rightMargin: Theme.pageMargin
            verticalCenter: parent.verticalCenter
        }
        text: toast.message
        elide: Text.ElideRight
        color: "#ffffff"
        font.family: Theme.fontFamily
        font.pixelSize: Theme.fontSmall
    }

    Timer {
        id: hideTimer
        interval: 4000
        onTriggered: toast.shown = false
    }

    MouseArea {
        anchors.fill: parent
        onClicked: toast.shown = false
    }
}
