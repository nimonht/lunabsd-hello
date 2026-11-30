// LunaBSD Hello: a window with a band on the left (the pages) and the page
// on the right; at the bottom, what runs now or how the last action went.
// The look is the installer's (lunabsd-installer): the same colours, type
// and components (LButton, Panel, PageHeader, MenuRow read them from `app`).
import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import com.lunabsd.hello

ApplicationWindow {
    id: app
    width: 1000
    height: 660
    minimumWidth: 860
    minimumHeight: 580
    visible: true
    title: hello.distroName + " Hello"
    color: cBg
    font.family: fSans
    font.pixelSize: 15

    readonly property color cBg: "#D1CDB7"        // parchment
    readonly property color cGrid: "#CAC5AE"
    readonly property color cPaper: "#DCD8C0"     // raised surfaces; text on ink
    readonly property color cWeak: "#BAB5A1"      // shadows, washes
    readonly property color cDisabled: "#8F8A76"
    readonly property color cSoft: "#58544A"      // secondary text
    readonly property color cInk: "#454138"       // text, bands, rules
    readonly property color cSignal: "#8A3322"    // errors
    readonly property color cOchre: "#5E4A1C"     // limitations
    readonly property string fSans: "IBM Plex Sans"
    readonly property string fMono: "IBM Plex Mono"

    property int page: 0
    readonly property var pages: ["Welcome", "Get started", "Settings", "Maintenance"]
    property string notice: ""     // how the last action went
    property bool noticeBad: false
    property int serial: 0         // goes up after every action: pages read their state again

    Hello {
        id: hello
        onActionFinished: (code, message) => {
            app.notice = message
            app.noticeBad = code !== 0
            app.serial++
        }
    }

    // the parchment as an item of its own: the window's colour is not part of a grab
    Rectangle {
        id: frame
        anchors.fill: parent
        color: app.cBg

        RowLayout {
            anchors.fill: parent
            spacing: 0

            Rectangle {
                Layout.fillHeight: true
                Layout.preferredWidth: 250
                color: app.cInk

                ColumnLayout {
                    anchors.fill: parent
                    anchors.margins: 26
                    spacing: 4

                    Label {
                        text: hello.distroName
                        color: app.cPaper
                        font.pixelSize: 28
                        font.weight: Font.Light
                        font.letterSpacing: 5
                        font.capitalization: Font.AllUppercase
                    }
                    Label {
                        text: "Hello"
                        color: app.cWeak
                        font.family: app.fMono
                        font.pixelSize: 12
                        font.letterSpacing: 2
                        Layout.bottomMargin: 30
                    }
                    Repeater {
                        model: app.pages
                        delegate: NavItem {
                            required property int index
                            required property string modelData
                            Layout.fillWidth: true
                            text: modelData
                            number: index + 1
                            current: app.page === index
                            onClicked: app.page = index
                        }
                    }
                    Item { Layout.fillHeight: true }
                    NavItem {
                        Layout.fillWidth: true
                        check: true
                        current: hello.autostart
                        text: "Show at start"
                        onClicked: hello.setShowAtStart(!hello.autostart)
                    }
                    Label {
                        Layout.topMargin: 14
                        text: hello.distroName + " " + hello.version
                              + (hello.codename !== "" ? " · " + hello.codename : "")
                        color: app.cWeak
                        font.family: app.fMono
                        font.pixelSize: 11
                    }
                    Label {
                        visible: hello.freebsdVersion !== ""
                        text: "FreeBSD " + hello.freebsdVersion
                        color: app.cWeak
                        font.family: app.fMono
                        font.pixelSize: 11
                    }
                }
            }

            ColumnLayout {
                Layout.fillWidth: true
                Layout.fillHeight: true
                spacing: 0

                StackLayout {
                    Layout.fillWidth: true
                    Layout.fillHeight: true
                    Layout.margins: 44
                    currentIndex: app.page
                    WelcomePage {}
                    StartPage {}
                    SettingsPage {}
                    MaintenancePage {}
                }

                // what runs now (ink, with progress), or how the last action went
                Rectangle {
                    Layout.fillWidth: true
                    implicitHeight: 52
                    visible: hello.busy || app.notice !== ""
                    color: hello.busy ? app.cInk : (app.noticeBad ? app.cSignal : app.cPaper)

                    Rectangle {
                        visible: hello.busy
                        anchors.bottom: parent.bottom
                        height: 3
                        color: app.cPaper
                        width: hello.progress >= 0 ? parent.width * hello.progress : parent.width * 0.25
                        x: hello.progress >= 0 ? 0 : sweep.pos
                        Behavior on width { NumberAnimation { duration: 150 } }
                    }
                    Item {
                        id: sweep
                        property real pos: 0
                        NumberAnimation on pos {
                            running: hello.busy && hello.progress < 0
                            loops: Animation.Infinite
                            from: 0
                            to: (app.width - 250) * 0.75
                            duration: 1400
                        }
                    }
                    RowLayout {
                        anchors.fill: parent
                        anchors.leftMargin: 44
                        anchors.rightMargin: 20
                        Label {
                            Layout.fillWidth: true
                            elide: Text.ElideRight
                            text: hello.busy ? hello.status : app.notice
                            color: hello.busy || app.noticeBad ? app.cPaper : app.cInk
                        }
                        LButton {
                            visible: !hello.busy
                            text: "OK"
                            onClicked: app.notice = ""
                        }
                    }
                }
            }
        }

    }

    // --screenshots DIR (CI): every page, saved as DIR/N-name.png, then quit
    function shoot(i) {
        app.page = i
        shotTimer.restart()
    }
    Timer {
        id: shotTimer
        interval: 900
        // (the window's own content item has no QML engine: grab the frame)
        onTriggered: frame.grabToImage(function (shot) {
            shot.saveToFile(hello.shots + "/" + (app.page + 1) + "-"
                            + app.pages[app.page].toLowerCase().replace(" ", "-") + ".png")
            if (app.page + 1 < app.pages.length)
                app.shoot(app.page + 1)
            else
                Qt.quit()
        })
    }
    Component.onCompleted: if (hello.shots !== "") shoot(0)
}
