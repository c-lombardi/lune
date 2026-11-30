pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import com.lune.player

// Every dialog's base: a title bar with a button that closes it, as Cancel
// or Close would, and a grip in the corner that resizes it, centered in the
// window and kept clear of its edges. The source tests keep other dialogs
// from using Dialog.
Dialog {
    id: dialog
    required property real preferredWidth
    // Fits the content when 0.
    property real preferredHeight: 0
    property real minimumWidth: 280
    // A dialog that fits its content can't be made smaller than it, unless
    // its content scrolls and it lowers this.
    property real minimumHeight: preferredHeight > 0 ? 200 : implicitHeight
    // What the grip set, or -1 before it is used.
    property real resizedWidth: -1
    property real resizedHeight: -1

    function fitWidth(w: real): real {
        return Math.min(Math.max(w, minimumWidth), parent.width - 2 * Theme.dialogMargin)
    }
    function fitHeight(h: real): real {
        return Math.min(Math.max(h, minimumHeight), parent.height - 2 * Theme.dialogMargin)
    }

    parent: Overlay.overlay
    anchors.centerIn: parent
    width: fitWidth(resizedWidth >= 0 ? resizedWidth : preferredWidth)
    height: fitHeight(resizedHeight >= 0 ? resizedHeight : preferredHeight > 0 ? preferredHeight : implicitHeight)
    padding: Theme.dialogPadding
    topPadding: 8

    header: Control {
        padding: 12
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

    Item {
        // The popup's own item, so it sits above the footer, in the corner.
        parent: dialog.contentItem.parent
        z: 1
        anchors.right: parent?.right
        anchors.bottom: parent?.bottom
        width: 20
        height: 20

        PathIcon {
            anchors.fill: parent
            anchors.margins: 3
            name: "grip"
            color: palette.dark
        }
        MouseArea {
            property point pressedAt
            property size startSize
            anchors.fill: parent
            cursorShape: Qt.SizeFDiagCursor
            // In the window's coordinates: the grip moves as the dialog grows.
            onPressed: mouse => {
                pressedAt = mapToItem(null, mouse.x, mouse.y)
                startSize = Qt.size(dialog.width, dialog.height)
            }
            // Centered, the dialog grows on both sides, so it grows by twice
            // the drag to keep the grip under the pointer.
            onPositionChanged: mouse => {
                const at = mapToItem(null, mouse.x, mouse.y)
                dialog.resizedWidth = dialog.fitWidth(startSize.width + 2 * (at.x - pressedAt.x))
                dialog.resizedHeight = dialog.fitHeight(startSize.height + 2 * (at.y - pressedAt.y))
            }
        }
    }
}
