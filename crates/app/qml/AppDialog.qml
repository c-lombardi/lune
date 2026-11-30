pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import com.lune.player

// Every dialog's base: a title bar with a button that closes it, as Cancel
// or Close would, centered in the window and kept clear of its edges. The
// source tests keep other dialogs from using Dialog.
Dialog {
    id: dialog
    required property real preferredWidth
    // Fits the content when 0.
    property real preferredHeight: 0

    parent: Overlay.overlay
    anchors.centerIn: parent
    width: Math.min(preferredWidth, parent.width - 2 * Theme.dialogMargin)
    height: preferredHeight > 0 ? Math.min(preferredHeight, parent.height - 2 * Theme.dialogMargin) : implicitHeight
    padding: Theme.dialogPadding
    topPadding: 4

    header: Control {
        padding: 8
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

    footer: DialogButtonBox {
        visible: count > 0
        padding: Theme.dialogPadding
        topPadding: 0
    }
}
