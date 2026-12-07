import QtQuick
import Mosaic.Controls

// Seletor de hora do Windows Phone em tela cheia: colunas de quadrados que
// rolam em loop (horas e minutos; no relógio de 12 horas, mais uma coluna
// AM/PM sem loop), o quadrado escolhido na cor de destaque, e a AppBar com
// "concluído" e "cancelar". Voltar fecha sem mudar nada.
//
//     TimePicker {
//         id: picker
//         onAccepted: (hour, minute) => { … }
//     }
//     picker.open(7, 30)
//
// Cobre o item pai inteiro: declare-o como filho direto da página, depois do
// resto do conteúdo. Depende só de Theme, Label, AppBar e AppBarButton, para
// poder ir para o mosaic-controls como está.
Item {
    id: picker

    property string title: "escolher hora"
    // Padrão: o formato curto de hora do idioma ("HH:mm" no pt-BR, sem AM/PM).
    property bool use24Hour: !/a/i.test(Qt.locale().timeFormat(Locale.ShortFormat))
    // De quantos em quantos minutos a coluna dos minutos anda (1, 5, 15…).
    property int minuteStep: 1
    // Só leitura: true enquanto o seletor está na tela.
    property bool opened: false

    signal accepted(int hour, int minute)
    signal rejected()

    // Espaço entre quadrados e entre colunas: 6 no WP.
    readonly property real gap: 5.4
    // Sempre três colunas de largura, como no WP: no relógio de 24 horas a
    // terceira fica vazia.
    readonly property real cellSize: (width - Theme.pageMargin * 2 - gap * 2) / 3

    readonly property var hourLabels: use24Hour
        ? range(24).map(h => pad(h))
        : range(12).map(h => String(h + 1))
    readonly property var minuteLabels: range(Math.floor(60 / Math.max(1, minuteStep))).map(i => pad(i * minuteStep))

    function range(n) { return Array.from({ length: n }, (_, i) => i) }
    function pad(n) { return n < 10 ? "0" + n : String(n) }

    function open(hour, minute) {
        const h = ((hour % 24) + 24) % 24
        // No relógio de 12 horas o índice 0 é "1" e o 11 é "12".
        hours.currentIndex = use24Hour ? h : (h + 11) % 12
        minutes.currentIndex = Math.round(minute / Math.max(1, minuteStep)) % minuteLabels.length
        meridiem.currentIndex = h >= 12 ? 1 : 0
        opened = true
        backCatcher.forceActiveFocus()
    }

    function accept() {
        opened = false
        accepted(selectedHour(), selectedMinute())
    }

    function reject() {
        opened = false
        rejected()
    }

    function selectedHour() {
        if (use24Hour) return hours.currentIndex
        return (hours.currentIndex + 1) % 12 + meridiem.currentIndex * 12
    }

    function selectedMinute() {
        return minutes.currentIndex * Math.max(1, minuteStep)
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

    // Um quadrado: o número no canto de baixo à esquerda, como um bloco.
    // (Componentes inline não enxergam os ids deste arquivo: o tamanho vem
    // por propriedade.)
    component Cell: Rectangle {
        id: cell

        property real size
        property string label
        property bool isCurrent: false
        // A coluna está rolando: todos os quadrados aparecem inteiros.
        property bool isRolling: false
        signal tapped()

        width: size
        height: size
        color: isCurrent ? Theme.accent : "transparent"
        border.color: isCurrent ? Theme.accent : Theme.chromeLight
        border.width: 2.7
        opacity: isCurrent || isRolling ? 1 : 0.5
        Behavior on opacity { NumberAnimation { duration: Theme.durationFast } }

        Text {
            anchors { left: parent.left; bottom: parent.bottom; leftMargin: 8.1; bottomMargin: 2.7 }
            text: cell.label
            color: Theme.foreground
            font.family: Theme.fontFamily
            font.pixelSize: Theme.fontExtraLarge
        }

        MouseArea {
            anchors.fill: parent
            onClicked: cell.tapped()
        }
    }

    // Uma coluna que rola em loop; o item atual fica sempre no meio.
    component LoopColumn: PathView {
        id: column

        property var labels: []
        property real cellSize
        property real gap
        readonly property real step: cellSize + gap

        width: cellSize
        height: parent ? parent.height : 0
        model: labels.length
        // Itens que cabem na altura, mais um de cada lado para entrar rolando.
        pathItemCount: Math.max(1, Math.min(labels.length, Math.ceil(height / step) + 2))
        preferredHighlightBegin: 0.5
        preferredHighlightEnd: 0.5
        highlightRangeMode: PathView.StrictlyEnforceRange
        snapMode: PathView.SnapToItem
        highlightMoveDuration: Theme.durationNormal
        // Caminho reto e vertical com `pathItemCount` passos de um quadrado
        // mais o espaço, centrado na coluna.
        path: Path {
            startX: column.width / 2
            startY: column.height / 2 - column.pathItemCount * column.step / 2
            PathLine {
                x: column.width / 2
                y: column.height / 2 + column.pathItemCount * column.step / 2
            }
        }

        delegate: Cell {
            required property int index
            size: column.cellSize
            label: column.labels[index] || ""
            isCurrent: PathView.isCurrentItem
            isRolling: column.moving || column.dragging
            onTapped: column.currentIndex = index
        }
    }

    Rectangle {
        anchors.fill: parent
        color: Theme.background
        // Não deixa o toque passar para a página de baixo.
        MouseArea { anchors.fill: parent }
    }

    Label {
        id: titleLabel
        x: Theme.pageMargin
        y: Theme.margin
        text: picker.title
        textStyle: "title"
    }

    Row {
        id: columns
        x: Theme.pageMargin
        anchors { top: titleLabel.bottom; topMargin: Theme.margin; bottom: bar.top }
        width: picker.width - Theme.pageMargin * 2
        spacing: picker.gap
        clip: true

        LoopColumn { id: hours; labels: picker.hourLabels; cellSize: picker.cellSize; gap: picker.gap }
        LoopColumn { id: minutes; labels: picker.minuteLabels; cellSize: picker.cellSize; gap: picker.gap }

        // AM/PM: só dois itens, então rola sem loop.
        ListView {
            id: meridiem
            visible: !picker.use24Hour
            width: picker.cellSize
            height: columns.height
            model: [Qt.locale().amText, Qt.locale().pmText]
            spacing: picker.gap
            preferredHighlightBegin: (height - picker.cellSize) / 2
            preferredHighlightEnd: (height + picker.cellSize) / 2
            highlightRangeMode: ListView.StrictlyEnforceRange
            snapMode: ListView.SnapToItem
            highlightMoveDuration: Theme.durationNormal
            delegate: Cell {
                required property int index
                required property string modelData
                size: picker.cellSize
                label: modelData
                isCurrent: ListView.isCurrentItem
                isRolling: meridiem.moving || meridiem.dragging
                onTapped: meridiem.currentIndex = index
            }
        }
    }

    AppBar {
        id: bar
        buttons: [
            AppBarButton { icon: "checkmark"; text: "concluído"; onClicked: picker.accept() },
            AppBarButton { icon: "dismiss"; text: "cancelar"; onClicked: picker.reject() }
        ]
    }

    // Voltar (ou Esc no computador) cancela.
    Item {
        id: backCatcher
        focus: picker.opened
        Keys.onBackPressed: (event) => { picker.reject(); event.accepted = true }
        Keys.onEscapePressed: (event) => { picker.reject(); event.accepted = true }
    }
}
