pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import com.lune.player

AppDialog {
    title: qsTr("About Lune")
    modal: true
    standardButtons: Dialog.Close

    ColumnLayout {
        anchors.fill: parent
        spacing: 12

        Image {
            Layout.alignment: Qt.AlignHCenter
            Layout.topMargin: 12
            // Qt's SVG renderer drops the icon's masks and blurs, so it shows
            // the PNG rendered from it.
            source: "icons/lune.png"
            sourceSize: Qt.size(128, 128)
        }

        Label {
            Layout.alignment: Qt.AlignHCenter
            text: qsTr("Lune")
            font.bold: true
            font.pointSize: Theme.titlePointSize
        }

        Label {
            Layout.alignment: Qt.AlignHCenter
            text: qsTr("Version %1").arg(Qt.application.version)
            opacity: 0.7
        }

        ColumnLayout {
            Layout.fillWidth: true
            visible: Preferences.logFile !== ""
            spacing: 4

            Label {
                text: qsTr("Log file")
                font.bold: true
            }
            // Selectable, so it can be copied into a bug report.
            TextField {
                Layout.fillWidth: true
                readOnly: true
                selectByMouse: true
                text: Preferences.logFile
                Component.onCompleted: cursorPosition = 0
            }
        }

        Label {
            Layout.alignment: Qt.AlignHCenter
            Layout.bottomMargin: 12
            text: "<a href=\"https://github.com/fritojay/lune/releases\">%1</a>".arg(qsTr("Check for updates"))
            textFormat: Text.StyledText
            onLinkActivated: link => Qt.openUrlExternally(link)

            HoverHandler {
                cursorShape: Qt.PointingHandCursor
            }
        }
    }

    Button {
        id: copyLogPath
        text: qsTr("Copy Log Path")
        DialogButtonBox.buttonRole: DialogButtonBox.ActionRole
        onClicked: {
            Preferences.copyLogFile()
            copied.show(qsTr("Log path copied"))
        }
    }
    // Beside Close: the footer holds the standard buttons.
    Component.onCompleted: {
        if (Preferences.logFile !== "")
            (footer as DialogButtonBox).addItem(copyLogPath)
        else
            copyLogPath.destroy()
    }

    Toast {
        id: copied
    }
}
