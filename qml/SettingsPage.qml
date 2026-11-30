// The services LunaBSD sets up, each switched on or off (through the helper).
import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

ColumnLayout {
    id: page
    spacing: 0
    onVisibleChanged: if (visible) header.play()

    readonly property var services: [
        { name: "pf", title: "Firewall", text: "Blocks connections from outside that you did not start. Best kept on." },
        { name: "sshd", title: "Remote login (SSH)", text: "Lets you log in to this computer from another one over the network." },
        { name: "cupsd", title: "Printing", text: "The print service: needed to print and to set up printers." },
        { name: "avahi_daemon", title: "Find devices on the network", text: "Finds printers, scanners and shared folders on your network by themselves." },
        { name: "ntpd", title: "Set the clock from the internet", text: "Keeps the time right; secure websites need it." }
    ]

    PageHeader {
        id: header
        title: "Settings"
        code: "03"
        subtitle: "What runs in the background. A change takes effect at once and stays after a restart; "
                  + "it asks for your password."
    }
    Panel {
        Layout.fillWidth: true
        Layout.topMargin: 30
        title: "Services"
        padding: 8
        ColumnLayout {
            width: parent.width
            spacing: 6
            Repeater {
                model: page.services
                delegate: MenuRow {
                    required property var modelData
                    kind: "check"
                    enabled: hello.helperAvailable() && !hello.busy
                    // read again after every action (app.serial)
                    checked: app.serial >= 0 && hello.serviceEnabled(modelData.name)
                    title: modelData.title
                    text: modelData.text
                    tag: modelData.name
                    onClicked: hello.setService(modelData.name, !checked)
                }
            }
        }
    }
    Item { Layout.fillHeight: true }
}
