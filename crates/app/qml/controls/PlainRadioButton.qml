import QtQuick
import QtQuick.Controls
import com.lune.player

// Fusion draws the checked dot in the text color over a lightened base, which
// Windows' palette leaves too close to tell apart. Here the ring is a tint of
// the text and the dot is the accent, which stands out on the base.
RadioButton {
    id: radio

    indicator: Rectangle {
        x: radio.mirrored ? radio.width - width - radio.rightPadding : radio.leftPadding
        y: radio.topPadding + (radio.availableHeight - height) / 2
        implicitWidth: 14
        implicitHeight: 14
        radius: width / 2
        color: radio.palette.base
        border.width: radio.visualFocus ? 2 : 1
        border.color: radio.visualFocus ? Theme.accentColor(radio.palette) : Theme.tint(radio.palette, 0.5)

        Rectangle {
            anchors.centerIn: parent
            width: 6
            height: 6
            radius: width / 2
            color: Theme.accentColor(radio.palette)
            visible: radio.checked
        }
    }
}
