// The first things to do: update, install software.
import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

ColumnLayout {
    spacing: 0
    onVisibleChanged: if (visible) header.play()

    PageHeader {
        id: header
        title: "Get started"
        code: "02"
        subtitle: "Updates make a restore point first (a boot environment): if something goes wrong, "
                  + "pick the one from before in the boot menu."
    }
    Panel {
        Layout.fillWidth: true
        Layout.topMargin: 30
        title: "Software"
        padding: 8
        ColumnLayout {
            width: parent.width
            spacing: 6
            MenuRow {
                kind: "action"
                enabled: hello.upgradeAvailable() && !hello.busy
                title: "Update the system"
                text: "Download and install the newest versions of everything installed. Asks for your password."
                onClicked: hello.upgrade()
            }
            MenuRow {
                kind: "action"
                enabled: hello.packageInstallerAvailable()
                title: "Install software"
                text: hello.packageInstallerAvailable()
                      ? "Browse the programs " + hello.distroName + " can install, and add or remove them."
                      : "The package installer is not installed yet. In a terminal: doas pkg install lunabsd-packageinstaller"
                onClicked: hello.openPackageInstaller()
            }
        }
    }
    Label {
        visible: !hello.upgradeAvailable()
        Layout.fillWidth: true
        Layout.topMargin: 18
        wrapMode: Text.Wrap
        color: app.cOchre
        text: !hello.helperAvailable()
              ? "Updating from here needs " + hello.distroName + "'s helper. In a terminal: "
                + "doas pkg install lunabsd-helper (or update with: sysup)."
              : "Updating from here needs sysup, which " + hello.distroName + " sets up on systems "
                + "installed on ZFS. In a terminal: doas freebsd-update fetch install, then doas pkg upgrade."
    }
    Item { Layout.fillHeight: true }
}
