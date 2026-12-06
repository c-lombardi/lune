import QtQuick
import QtQuick.Templates as T
import com.lune.player

// A tool button's icon, drawn as a shape at the button's icon size and color.
// An SVG in icon.source tinted through icon.color fills its whole square on
// Windows, so tool buttons set this as their contentItem instead.
Item {
    id: toolIcon
    required property T.AbstractButton button
    required property string name

    implicitWidth: button.icon.width
    implicitHeight: button.icon.height

    PathIcon {
        anchors.centerIn: parent
        width: toolIcon.implicitWidth
        height: toolIcon.implicitHeight
        name: toolIcon.name
        // A button's icon.color is transparent until set.
        color: toolIcon.button.icon.color.a > 0 ? toolIcon.button.icon.color : toolIcon.button.palette.buttonText
    }
}
