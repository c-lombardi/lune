import QtQuick
import QtQuick.Controls

// Made with createObject, and gone once closed.
AppDialog {
    id: notice
    required property string text

    preferredWidth: 440
    modal: true
    standardButtons: Dialog.Ok
    onClosed: destroy()

    Label {
        width: parent.width
        wrapMode: Text.WordWrap
        textFormat: Text.PlainText
        text: notice.text
    }
}
