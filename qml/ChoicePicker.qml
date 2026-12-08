import QtQuick
import Mosaic.Controls

// Escolha em tela cheia (o modo tela cheia do ListPicker do Windows Phone),
// com escolha múltipla, que o ListPicker do Mosaic.Controls não tem: o
// título em versalete e as opções em letra grande. Escolha única: tocar escolhe e fecha, a opção atual
// aparece na cor de destaque. Múltipla escolha: caixas de seleção e a AppBar
// com "concluído" e "cancelar". Voltar fecha sem mudar nada.
//
//     ChoicePicker {
//         id: repeatPicker
//         title: "repetir"
//         model: ["domingo", "segunda-feira", …]
//         multiSelect: true
//         onAccepted: (indices) => { … }
//     }
//     repeatPicker.open([1, 3, 5])
//
// Cobre o item pai inteiro, como o TimePicker do Mosaic.Controls.
Item {
    id: picker

    property string title
    // Textos das opções.
    property var model: []
    property bool multiSelect: false
    // Só leitura: true enquanto a lista está na tela.
    property bool opened: false
    // Índices marcados enquanto a lista está aberta.
    property var draft: []

    // Os índices escolhidos, em ordem crescente.
    signal accepted(var indices)
    signal rejected()

    function open(indices) {
        draft = (indices || []).slice()
        opened = true
        list.positionViewAtBeginning()
        backCatcher.forceActiveFocus()
    }

    function accept(indices) {
        opened = false
        accepted(indices.slice().sort((a, b) => a - b))
    }

    function reject() {
        opened = false
        rejected()
    }

    function isChecked(index) {
        return draft.indexOf(index) >= 0
    }

    function toggle(index) {
        if (!multiSelect) return accept([index])
        const rest = draft.filter(i => i !== index)
        draft = isChecked(index) ? rest : rest.concat([index])
    }

    anchors.fill: parent
    z: 1000
    visible: opacity > 0
    opacity: opened ? 1 : 0
    Behavior on opacity { NumberAnimation { duration: Theme.durationFast } }
    transform: Translate {
        y: picker.opened ? 0 : 40
        Behavior on y { NumberAnimation { duration: Theme.durationNormal; easing.type: Easing.OutCubic } }
    }

    Rectangle {
        anchors.fill: parent
        color: Theme.background
        MouseArea { anchors.fill: parent }
    }

    Label {
        id: titleLabel
        x: Theme.pageMargin
        y: Theme.margin
        text: picker.title
        textStyle: "title"
    }

    ListView {
        id: list
        anchors {
            top: titleLabel.bottom; topMargin: Theme.margin * 2
            left: parent.left; leftMargin: Theme.pageMargin
            right: parent.right; rightMargin: Theme.pageMargin
            bottom: parent.bottom; bottomMargin: picker.multiSelect ? 64.8 : 0
        }
        clip: true
        model: picker.model
        delegate: Tilt {
            id: row
            required property int index
            required property string modelData
            readonly property bool isChecked: picker.isChecked(index)

            width: ListView.view.width
            height: 58
            onClicked: picker.toggle(index)

            Rectangle {
                id: box
                visible: picker.multiSelect
                width: 29
                height: 29
                anchors.verticalCenter: parent.verticalCenter
                color: row.pressed ? Theme.accent : "transparent"
                border.color: Theme.foreground
                border.width: 2.7
                Icon {
                    anchors.centerIn: parent
                    name: "checkmark"
                    size: 22
                    visible: row.isChecked
                }
            }

            Text {
                anchors {
                    left: picker.multiSelect ? box.right : parent.left
                    leftMargin: picker.multiSelect ? 14 : 0
                    right: parent.right
                    verticalCenter: parent.verticalCenter
                }
                text: row.modelData
                elide: Text.ElideRight
                color: !picker.multiSelect && row.isChecked ? Theme.accent : Theme.foreground
                font.family: Theme.fontFamily
                font.pixelSize: Theme.fontLarge
                font.weight: Font.Light
            }
        }
    }

    AppBar {
        visible: picker.multiSelect
        buttons: [
            AppBarButton { icon: "checkmark"; text: "concluído"; onClicked: picker.accept(picker.draft) },
            AppBarButton { icon: "dismiss"; text: "cancelar"; onClicked: picker.reject() }
        ]
    }

    Item {
        id: backCatcher
        focus: picker.opened
        Keys.onBackPressed: (event) => { picker.reject(); event.accepted = true }
        Keys.onEscapePressed: (event) => { picker.reject(); event.accepted = true }
    }
}
