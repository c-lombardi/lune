import QtQuick
import QtQuick.Controls
import com.lune.player

// A ListView with the app's scroll bar, wheel scrolling, and fling speed.
ListView {
    id: list
    readonly property ListScrollBar scrollBar: bar
    // How far rows keep their text from the scroll bar.
    readonly property real gutter: bar.gutter
    property real keptY

    // A model reset puts the list back at its start; these keep its place.
    function keepPosition() {
        keptY = contentY
    }

    function restorePosition() {
        contentY = Math.min(keptY, Math.max(0, contentHeight - height))
    }

    clip: true
    boundsBehavior: Flickable.StopAtBounds
    maximumFlickVelocity: Theme.maxFlickVelocity
    ScrollBar.vertical: ListScrollBar {
        id: bar
    }
    WheelScroller {
        view: list
    }
}
