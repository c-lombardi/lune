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

        RowLayout {
            Layout.fillWidth: true
            visible: Preferences.logFile !== ""

            // Selectable, so it can be copied into a bug report.
            TextEdit {
                Layout.fillWidth: true
                wrapMode: TextEdit.WrapAnywhere
                readOnly: true
                selectByMouse: true
                textFormat: TextEdit.PlainText
                color: palette.text
                opacity: 0.7
                text: qsTr("Log: %1").arg(Preferences.logFile)
            }
            Button {
                text: qsTr("Copy Log Path")
                onClicked: {
                    Preferences.copyLogFile()
                    copied.show(qsTr("Log path copied"))
                }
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

    Toast {
        id: copied
    }
}
