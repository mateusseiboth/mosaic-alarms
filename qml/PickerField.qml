import QtQuick
import Mosaic.Controls

// Campo de escolha das telas de edição (hora, repetir, som, soneca): o nome
// em cinza acima e o valor numa caixa com borda. Tocar abre o seletor.
Tilt {
    id: field

    property string header
    property string value

    implicitWidth: 300
    implicitHeight: headerLabel.height + 4 + 48

    Label {
        id: headerLabel
        text: field.header
        textStyle: "subtle"
    }

    Rectangle {
        y: headerLabel.height + 4
        width: parent.width
        height: 48
        color: field.pressed ? Theme.foreground : "transparent"
        border.color: field.pressed ? Theme.foreground : Theme.border
        border.width: 2.7

        Text {
            anchors {
                left: parent.left; leftMargin: 10
                right: parent.right; rightMargin: 10
                verticalCenter: parent.verticalCenter
            }
            text: field.value
            elide: Text.ElideRight
            color: field.pressed ? Theme.background : Theme.foreground
            font.family: Theme.fontFamily
            font.pixelSize: Theme.fontMedium
        }
    }
}
