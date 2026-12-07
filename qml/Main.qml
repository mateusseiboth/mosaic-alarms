import QtQuick
import QtQuick.Window
import Mosaic.Controls
import Mosaic.Alarms

Window {
    id: win
    width: 432
    height: 960
    visible: true
    visibility: Qt.platform.pluginName === "eglfs" ? Window.FullScreen : Window.Windowed
    color: Theme.background
    title: "Alarmes"

    AlarmClock {
        id: clock
        onScheduled: (message) => toast.show("Alarme", message)
    }

    PageStack {
        id: stack
        anchors.fill: parent
        anchors.topMargin: Qt.platform.pluginName === "wayland" ? 0 : 26
        Component.onCompleted: push(Qt.resolvedUrl("AlarmsPage.qml"), { clock: clock })
    }

    Toast { id: toast }

    // O shell grava no alarms.json também (desliga o alarme de uma vez depois
    // que ele toca): relê quando o arquivo muda.
    Timer {
        interval: 3000
        running: true
        repeat: true
        onTriggered: clock.reload()
    }

    // Desenvolvimento: `--screenshots=<dir>` salva a lista, a edição, o
    // seletor de hora, o de dias e o aviso de quando o alarme toca.
    Timer {
        readonly property string dir: {
            const a = Qt.application.arguments.find(s => s.startsWith("--screenshots="))
            return a ? a.split("=")[1] : ""
        }
        property int step: 0
        interval: 1300
        repeat: true
        running: dir.length > 0
        onTriggered: {
            const save = n => win.contentItem.grabToImage(r => r.saveToFile(dir + "/" + n + ".png"))
            const editFirst = () => stack.push(Qt.resolvedUrl("AlarmEditPage.qml"), {
                clock: clock, alarm: JSON.parse(clock.alarmsJson)[0]
            })
            const steps = [
                () => save("alarms"),
                () => editFirst(),
                () => save("edit"),
                () => stack.currentItem.showTimePicker(),
                () => save("time"),
                () => { stack.pop(); editFirst() },
                () => stack.currentItem.showRepeatPicker(),
                () => save("repeat"),
                () => { stack.pop(); toast.show("Alarme", "toca em 7 horas e 12 minutos") },
                () => save("toast"),
            ]
            if (step < steps.length) steps[step]()
            else Qt.quit()
            step++
        }
    }
}
