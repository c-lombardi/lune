import QtQuick
import QtQuick.Controls
import com.lune.player

Popup {
    id: toast
    property alias text: message.text

    function show(text: string) {
        toast.text = text
        open()
        hide.restart()
    }

    parent: Overlay.overlay
    x: Math.round((parent.width - width) / 2)
    y: parent.height - height - Theme.dialogMargin
    closePolicy: Popup.NoAutoClose
    padding: 10
    leftPadding: 16
    rightPadding: 16

    background: Rectangle {
        color: palette.windowText
        radius: 6
    }
    contentItem: Label {
        id: message
        color: palette.window
        textFormat: Text.PlainText
    }

    Timer {
        id: hide
        interval: 2000
        onTriggered: toast.close()
    }
}
