import QtQuick
import Mosaic.Controls

// ALARMES: um alarme por linha, com a hora grande, o nome e os dias embaixo
// e a chave de ligar e desligar à direita. Tocar abre a edição; "selecionar"
// mostra caixas de seleção para excluir vários de uma vez.
Page {
    id: page

    property var clock
    readonly property var alarms: clock ? JSON.parse(clock.alarmsJson) : []
    property bool selecting: false
    property var selectedIds: []

    function edit(alarm) {
        page.stack.push(Qt.resolvedUrl("AlarmEditPage.qml"), { clock: page.clock, alarm: alarm })
    }

    function isSelected(id) {
        return selectedIds.indexOf(id) >= 0
    }

    function toggleSelected(id) {
        const rest = selectedIds.filter(x => x !== id)
        selectedIds = isSelected(id) ? rest : rest.concat([id])
    }

    function openOrSelect(alarm) {
        if (selecting) return toggleSelected(alarm.id)
        edit(alarm)
    }

    function startSelection() {
        selecting = true
        backCatcher.forceActiveFocus()
    }

    function leaveSelection() {
        selecting = false
        selectedIds = []
    }

    function deleteSelected() {
        clock.deleteAlarms(JSON.stringify(selectedIds))
        leaveSelection()
    }

    Rectangle { anchors.fill: parent; color: Theme.background }

    Label {
        id: title
        x: Theme.pageMargin
        y: Theme.margin
        text: "Alarmes"
        textStyle: "title"
    }

    Label {
        visible: page.alarms.length === 0
        x: Theme.pageMargin
        width: parent.width - Theme.pageMargin * 2
        anchors.top: title.bottom
        anchors.topMargin: Theme.margin * 2
        text: "Nenhum alarme. Toque em novo para criar um."
        textStyle: "subtle"
    }

    ListView {
        id: list
        anchors {
            top: title.bottom; topMargin: Theme.margin
            left: parent.left; right: parent.right
            bottom: parent.bottom; bottomMargin: 64.8
        }
        clip: true
        model: page.alarms
        delegate: Item {
            id: row
            required property var modelData
            readonly property bool isOn: modelData.enabled
            readonly property bool isMarked: page.isSelected(modelData.id)

            width: ListView.view.width
            height: texts.implicitHeight + Theme.margin * 2

            Tilt {
                id: body
                anchors {
                    left: parent.left
                    right: page.selecting ? parent.right : toggle.left
                    top: parent.top
                    bottom: parent.bottom
                }
                onClicked: page.openOrSelect(row.modelData)

                Rectangle {
                    id: box
                    visible: page.selecting
                    x: Theme.pageMargin
                    width: 29
                    height: 29
                    anchors.verticalCenter: parent.verticalCenter
                    color: body.pressed ? Theme.accent : "transparent"
                    border.color: Theme.foreground
                    border.width: 2.7
                    Icon {
                        anchors.centerIn: parent
                        name: "checkmark"
                        size: 22
                        visible: row.isMarked
                    }
                }

                // No modo de seleção as linhas andam para a direita e
                // abrem espaço para as caixas, como no WP.
                Column {
                    id: texts
                    x: page.selecting ? box.x + box.width + 14 : Theme.pageMargin
                    width: parent.width - x
                    anchors.verticalCenter: parent.verticalCenter
                    spacing: -2
                    Behavior on x { NumberAnimation { duration: Theme.durationFast; easing.type: Easing.OutCubic } }

                    // A hora grande, em fonte Light.
                    Text {
                        text: row.modelData.time_text
                        color: row.isOn ? Theme.foreground : Theme.subtle
                        font.family: Theme.fontFamily
                        font.pixelSize: 48
                        font.weight: Font.Light
                    }
                    Text {
                        width: parent.width
                        text: row.modelData.label
                        visible: text.length > 0
                        elide: Text.ElideRight
                        color: row.isOn ? Theme.foreground : Theme.subtle
                        font.family: Theme.fontFamily
                        font.pixelSize: Theme.fontNormal
                    }
                    Text {
                        width: parent.width
                        text: row.modelData.days_text
                        elide: Text.ElideRight
                        color: Theme.subtle
                        font.family: Theme.fontFamily
                        font.pixelSize: Theme.fontSmall
                    }
                }
            }

            // Fica fora do Tilt: a área de toque do Tilt cobre o conteúdo dele.
            ToggleSwitch {
                id: toggle
                visible: !page.selecting
                anchors { right: parent.right; rightMargin: Theme.pageMargin; verticalCenter: parent.verticalCenter }
                width: 62
                height: 44
                onText: ""
                offText: ""
                autoToggle: false
                checked: row.isOn
                onToggled: page.clock.setAlarmEnabled(row.modelData.id, !row.isOn)
            }
        }
    }

    AppBar {
        visible: !page.selecting
        buttons: [
            AppBarButton { icon: "add"; text: "novo"; onClicked: page.edit(null) },
            AppBarButton {
                icon: "multiselect"
                text: "selecionar"
                enabled: page.alarms.length > 0
                onClicked: page.startSelection()
            }
        ]
        menuItems: [
            AppBarMenuItem {
                text: "configurações"
                onTriggered: page.stack.push(Qt.resolvedUrl("AlarmSettingsPage.qml"), { clock: page.clock })
            }
        ]
    }

    AppBar {
        visible: page.selecting
        buttons: [
            AppBarButton {
                icon: "delete"
                text: "excluir"
                enabled: page.selectedIds.length > 0
                onClicked: page.deleteSelected()
            }
        ]
    }

    // No modo de seleção, Voltar sai da seleção em vez de fechar o app.
    Item {
        id: backCatcher
        focus: page.selecting
        Keys.onBackPressed: (event) => { page.leaveSelection(); event.accepted = true }
        Keys.onEscapePressed: (event) => { page.leaveSelection(); event.accepted = true }
    }
}
