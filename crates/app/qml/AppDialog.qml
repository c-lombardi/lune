pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

// Every dialog's base: a title bar with a button that closes it, as Cancel
// or Close would. The source tests keep other dialogs from using Dialog.
Dialog {
    id: dialog

    header: Control {
        padding: 6
        leftPadding: dialog.leftPadding
        contentItem: RowLayout {
            spacing: 6
            Label {
                Layout.fillWidth: true
                text: dialog.title
                textFormat: Text.PlainText
                elide: Text.ElideRight
                font.bold: true
            }
            ToolButton {
                id: closeButton
                contentItem: ToolIcon {
                    button: closeButton
                    name: "clear"
                }
                Accessible.name: qsTr("Close")
                ToolTip.visible: hovered
                ToolTip.text: qsTr("Close")
                onClicked: dialog.reject()
            }
        }
    }
}
