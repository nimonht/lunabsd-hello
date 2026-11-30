// Keeping the system tidy (through the helper).
import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

ColumnLayout {
    spacing: 0
    onVisibleChanged: if (visible) header.play()

    PageHeader {
        id: header
        title: "Maintenance"
        code: "04"
        subtitle: "Free space taken by software nothing needs any more and by old downloads. "
                  + "Nothing you made is touched."
    }
    Panel {
        Layout.fillWidth: true
        Layout.topMargin: 30
        title: "Tidy up"
        padding: 8
        ColumnLayout {
            width: parent.width
            spacing: 6
            MenuRow {
                kind: "action"
                enabled: hello.helperAvailable() && !hello.busy
                title: "Remove software nothing needs"
                text: "Packages that were installed for others which are gone now."
                onClicked: hello.autoremove()
            }
            MenuRow {
                kind: "action"
                enabled: hello.helperAvailable() && !hello.busy
                title: "Empty the download cache"
                text: "The packages kept after installing them. They are downloaded again when needed."
                onClicked: hello.clean()
            }
        }
    }
    Item { Layout.fillHeight: true }
}
