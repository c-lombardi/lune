pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Controls
import com.lune.player

// Made with createObject, and gone once closed.
AppDialog {
    id: nameDialog
    property alias name: field.text
    signal chosen(string name)

    preferredWidth: 360
    modal: true
    standardButtons: Dialog.Ok | Dialog.Cancel

    Component.onCompleted: standardButton(Dialog.Ok).enabled = Qt.binding(() => field.text.trim() !== "")
    onOpened: {
        field.selectAll()
        field.forceActiveFocus()
    }
    onAccepted: chosen(field.text)
    onClosed: destroy()

    TextField {
        id: field
        width: parent.width
        onAccepted: if (text.trim() !== "") {
            nameDialog.accept()
        }
    }
}
