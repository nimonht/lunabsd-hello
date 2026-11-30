// What LunaBSD is, and where to read more or ask.
import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

ColumnLayout {
    spacing: 0
    onVisibleChanged: if (visible) header.play()

    PageHeader {
        id: header
        title: "Welcome"
        code: "01"
        subtitle: hello.distroName + " is FreeBSD, set up as a desktop. This window helps with the "
                  + "first steps; it is always in the applications menu."
    }
    Panel {
        Layout.fillWidth: true
        Layout.topMargin: 30
        title: "Find your way"
        padding: 8
        ColumnLayout {
            width: parent.width
            spacing: 6
            MenuRow {
                kind: "action"
                title: "The guide"
                text: "Everyday tasks, explained: software, updates, Wi-Fi, printing, games."
                onClicked: Qt.openUrlExternally(hello.docsUrl)
            }
            MenuRow {
                kind: "action"
                title: "Report a problem or ask"
                text: "Something does not work, or you have a question: tell us, with what you saw."
                onClicked: Qt.openUrlExternally(hello.bugUrl)
            }
            MenuRow {
                kind: "action"
                title: hello.distroName + "'s website"
                text: "News, the newest version, and what works on which computers."
                onClicked: Qt.openUrlExternally(hello.siteUrl)
            }
        }
    }
    Item { Layout.fillHeight: true }
}
