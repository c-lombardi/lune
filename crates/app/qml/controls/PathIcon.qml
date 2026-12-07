pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Shapes

Shape {
    id: pathIcon
    required property string name
    property color color: palette.text

    readonly property var paths: ({
        "now-playing": { fill: "M5 9h3.5L13 5v14l-4.5-4H5z", stroke: "M16.5 9a4 4 0 0 1 0 6" },
        "note": { fill: "M4 17.5a2.5 2.5 0 1 0 5 0a2.5 2.5 0 1 0-5 0zM15 15a2.5 2.5 0 1 0 5 0a2.5 2.5 0 1 0-5 0z",
                  stroke: "M9 17.5V6l11-2.5v11.5" },
        "play": { fill: "M8 5.5v13a1 1 0 0 0 1.5.86l10.5-6.5a1 1 0 0 0 0-1.72L9.5 4.64A1 1 0 0 0 8 5.5z", stroke: "" },
        "pause": { fill: "M7 5h2a1 1 0 0 1 1 1v12a1 1 0 0 1-1 1H7a1 1 0 0 1-1-1V6a1 1 0 0 1 1-1zM15 5h2a1 1 0 0 1 1 1v12a1 1 0 0 1-1 1h-2a1 1 0 0 1-1-1V6a1 1 0 0 1 1-1z",
                   stroke: "" },
        "previous": { fill: "M19 6.3v11.4a1 1 0 0 1-1.53.85L9 13.27a1.5 1.5 0 0 1 0-2.54l8.47-5.28A1 1 0 0 1 19 6.3z",
                      stroke: "M6 5v14" },
        "next": { fill: "M5 6.3v11.4a1 1 0 0 0 1.53.85L15 13.27a1.5 1.5 0 0 0 0-2.54L6.53 5.45A1 1 0 0 0 5 6.3z",
                  stroke: "M18 5v14" },
        "queue": { fill: "", stroke: "M4 7h16M4 12h16M4 17h16" },
        "list": { fill: "", stroke: "M4 6h16M4 12h16M4 18h16" },
        "grid": { fill: "M5 4h4a1 1 0 0 1 1 1v4a1 1 0 0 1-1 1H5a1 1 0 0 1-1-1V5a1 1 0 0 1 1-1zM15 4h4a1 1 0 0 1 1 1v4a1 1 0 0 1-1 1h-4a1 1 0 0 1-1-1V5a1 1 0 0 1 1-1zM5 14h4a1 1 0 0 1 1 1v4a1 1 0 0 1-1 1H5a1 1 0 0 1-1-1v-4a1 1 0 0 1 1-1zM15 14h4a1 1 0 0 1 1 1v4a1 1 0 0 1-1 1h-4a1 1 0 0 1-1-1v-4a1 1 0 0 1 1-1z",
                  stroke: "" },
        "clear": { fill: "", stroke: "M6 6l12 12M18 6L6 18" },
        "grip": { fill: "", stroke: "M20 8L8 20M20 14l-6 6" },
        "shuffle": { fill: "", stroke: "M3 7h3.5c2 0 3.2.9 4.3 2.6l2.4 4.8c1.1 1.7 2.3 2.6 4.3 2.6H20M3 17h3.5c1.4 0 2.4-.4 3.2-1.2M13.3 8.2C14.1 7.4 15.1 7 16.5 7H20M17.5 4.5 20 7l-2.5 2.5M17.5 14.5 20 17l-2.5 2.5" },
        "repeat": { fill: "", stroke: "M4 11V9.5A3.5 3.5 0 0 1 7.5 6H20M17 3l3 3-3 3M20 13v1.5a3.5 3.5 0 0 1-3.5 3.5H4M7 21l-3-3 3-3" },
        "repeat-one": { fill: "", stroke: "M4 11V9.5A3.5 3.5 0 0 1 7.5 6H20M17 3l3 3-3 3M20 13v1.5a3.5 3.5 0 0 1-3.5 3.5H4M7 21l-3-3 3-3M11 10.5l1.5-1v5" },
        "volume-high": { fill: "M3 9h4l5-4v14l-5-4H3z", stroke: "M15.5 9a4 4 0 0 1 0 6M18.5 6a8 8 0 0 1 0 12" },
        "volume-low": { fill: "M3 9h4l5-4v14l-5-4H3z", stroke: "M15.5 9a4 4 0 0 1 0 6" },
        "volume-muted": { fill: "M3 9h4l5-4v14l-5-4H3z", stroke: "M16 9l6 6M22 9l-6 6" },
    })
    readonly property var path: paths[name] ?? { fill: "", stroke: "" }

    implicitWidth: 16
    implicitHeight: 16
    preferredRendererType: Shape.CurveRenderer
    transform: Scale {
        xScale: pathIcon.width / 24
        yScale: pathIcon.height / 24
    }

    ShapePath {
        fillColor: pathIcon.color
        strokeColor: "transparent"
        PathSvg {
            path: pathIcon.path.fill
        }
    }
    ShapePath {
        fillColor: "transparent"
        strokeColor: pathIcon.path.stroke ? pathIcon.color : "transparent"
        strokeWidth: 2
        capStyle: ShapePath.RoundCap
        joinStyle: ShapePath.RoundJoin
        PathSvg {
            path: pathIcon.path.stroke
        }
    }
}
