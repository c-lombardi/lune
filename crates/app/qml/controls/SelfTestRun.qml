import QtQuick
import com.lune.player

// --self-test: once the library loads, drives search, filters, playback, the
// queue and settings through the same QML objects the views use, reports
// every check through `SelfTest`, and exits with whether all of them passed.
// Inert without the flag.
Item {
    id: selfTest

    /// The queue pane's row count.
    property int queueCount: 0

    property int phase: -1
    property int elapsed: 0
    property int settle: 0
    property int total: 0
    property int firstTrackId: -1

    function check(name, ok, detail) {
        SelfTest.check(name, !!ok, "" + (detail === undefined ? "" : detail))
    }

    function go(to) {
        phase = to
        elapsed = 0
    }

    function start() {
        if (!SelfTest.enabled || phase >= 0) {
            return
        }
        go(0)
        tick.start()
    }

    function checkSettings() {
        go(8)
        const speed = Preferences.scrollSpeed
        const wanted = speed === 6 ? 7 : 6
        Preferences.scrollSpeed = wanted
        check("settings save a change", Preferences.scrollSpeed === wanted,
              "scroll speed " + Preferences.scrollSpeed)
        const gapless = Preferences.gapless
        Preferences.gapless = !gapless
        check("settings apply a toggle", Preferences.gapless === !gapless,
              "gapless " + Preferences.gapless)
        Preferences.gapless = gapless
        check("settings keep the restored value", Preferences.gapless === gapless,
              "gapless " + Preferences.gapless)
        Qt.exit(SelfTest.finish())
    }

    function step(ms) {
        elapsed += ms

        if (phase === 0) {
            if (!Filters.loading && Filters.trackCount > 0) {
                total = Filters.trackCount
                check("library loads the generated files", total === 12, total + " tracks")
                check("the library reports no problems",
                      Library.missingCount === 0 && Library.error === "",
                      "missing " + Library.missingCount + ", error '" + Library.error + "'")
                check("the settings folder reached the library", Library.folders.length === 1,
                      Library.folders.length + " folder(s)")
                Filters.setSearch("Kestrel")
                settle = 800
                go(1)
            } else if (elapsed > 10000) {
                check("library loads the generated files", false, "timed out")
                checkSettings()
            }
        } else if (phase === 1) {
            if (settle > 0) {
                settle -= ms
                return
            }
            check("search narrows the view", Filters.trackCount === 4,
                  "Kestrel -> " + Filters.trackCount + " of " + total)
            Filters.setSearch("no such fixture")
            settle = 800
            go(2)
        } else if (phase === 2) {
            if (settle > 0) {
                settle -= ms
                return
            }
            check("search with no match empties the view", Filters.trackCount === 0,
                  Filters.trackCount + " tracks")
            Filters.setSearch("")
            settle = 800
            go(3)
        } else if (phase === 3) {
            if (settle > 0) {
                settle -= ms
                return
            }
            check("clearing the search restores the view", Filters.trackCount === total,
                  Filters.trackCount + " of " + total)
            Filters.select(1)
            settle = 400
            go(4)
        } else if (phase === 4) {
            if (settle > 0) {
                settle -= ms
                return
            }
            check("a filter selects a subset",
                  Filters.trackCount > 0 && Filters.trackCount < total,
                  Filters.trackCount + " of " + total)
            Filters.select(0)
            settle = 400
            go(5)
        } else if (phase === 5) {
            if (settle > 0) {
                settle -= ms
                return
            }
            check("the unfiltered view comes back", Filters.trackCount === total,
                  Filters.trackCount + " of " + total)
            Player.setVolume(0)
            Player.play("view", 0)
            go(6)
        } else if (phase === 6) {
            if (Player.playing && Player.position > 0.05) {
                check("playback starts", true,
                      Player.title + " at " + Player.position.toFixed(2) + " s")
                check("the player shows the track",
                      Player.hasTrack && Player.title !== "" && Player.duration > 0,
                      Player.title + " / " + Player.duration.toFixed(1) + " s")
                check("the queue holds the whole view", queueCount === total,
                      queueCount + " of " + total)
                check("the queue starts at the played row", Player.queueIndex === 0,
                      "row " + Player.queueIndex)
                firstTrackId = Player.currentTrackId
                Player.next()
                settle = 700
                go(7)
            } else if (elapsed > 12000) {
                check("playback starts", false,
                      "timed out: available " + Player.available + ", playing " + Player.playing)
                checkSettings()
            }
        } else if (phase === 7) {
            if (Player.queueIndex === 1) {
                check("next moves through the queue", Player.currentTrackId !== firstTrackId,
                      "row 1, track " + Player.currentTrackId)
                check("the queue keeps its rows", queueCount === total,
                      queueCount + " of " + total)
                checkSettings()
            } else if (elapsed > 8000) {
                check("next moves through the queue", false, "queue row " + Player.queueIndex)
                checkSettings()
            }
        }
    }

    Timer {
        id: startTimer
        interval: 100
        onTriggered: selfTest.start()
    }

    Timer {
        id: tick
        interval: 100
        repeat: true
        onTriggered: selfTest.step(interval)
    }

    Component.onCompleted: if (SelfTest.enabled) startTimer.start()
}
