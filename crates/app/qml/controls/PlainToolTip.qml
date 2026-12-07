import QtQuick
import QtQuick.Controls

// The style's tool tip shows text that looks like markup as rich text, so a
// tag holding HTML would be styled, or load an image from a URL. Text that
// can hold tags or paths goes in this one, which shows it as written.
//
// It is drawn in the window's colors rather than the tool tip ones, which
// macOS sets to a see-through background with black text even in dark mode.
ToolTip {
    id: control

    contentItem: Text {
        text: control.text
        textFormat: Text.PlainText
        font: control.font
        wrapMode: Text.Wrap
        color: control.palette.windowText
    }

    background: Rectangle {
        color: control.palette.window
        border.color: control.palette.mid
    }
}
