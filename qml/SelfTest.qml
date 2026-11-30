import QtQuick
import com.lunabsd.hello

Window {
    id: win
    width: 480
    height: 320
    visible: true
    title: "LunaBSD Hello (test build)"

    Probe { id: probe }
    Hello { id: hello }

    // a binding that calls a method returning a value: it must follow its input
    readonly property int doubled: probe.twice(probe.count)
    property int signalled: -1

    Connections {
        target: probe
        function onPinged(value) { win.signalled = value }
    }

    Text {
        anchors.centerIn: parent
        text: probe.greet("Luna") + " (" + win.doubled + ")"
    }

    function check(what, got, want) {
        if (got === want)
            return 0
        console.error("FAIL: " + what + ": got " + got + " (" + typeof got + "), want " + want)
        return 1
    }

    Component.onCompleted: {
        if (!probe.selftest)
            return
        var bad = 0, n = 0
        for (var i = 0; i < 100; i++) {
            bad += check("twice(" + i + ")", probe.twice(i), 2 * i)
            bad += check("greet", probe.greet("Luna " + i), "Hello, Luna " + i)
            bad += check("even(" + i + ")", probe.even(i), i % 2 === 0)
            probe.count = i + 1
            bad += check("the binding after count = " + (i + 1), win.doubled, 2 * (i + 1))
            probe.ping(i)
            bad += check("the signal's argument", win.signalled, i)
            bad += check("a property set in Rust", probe.label, "pinged " + i)
            n += 6
        }
        // Hello's backend: values from it reach QML
        bad += check("Hello: the distribution's name", hello.distroName.length > 0, true)
        bad += check("Hello: serviceEnabled gives a yes or no", typeof hello.serviceEnabled("sshd"), "boolean")
        bad += check("Hello: a service it may not change counts as off", hello.serviceEnabled("sendmail"), false)
        bad += check("Hello: helperAvailable gives a yes or no", typeof hello.helperAvailable(), "boolean")
        bad += check("Hello: packageInstallerAvailable gives a yes or no", typeof hello.packageInstallerAvailable(), "boolean")
        bad += check("Hello: nothing runs at the start", hello.busy, false)
        bad += check("Hello: no progress at the start", hello.progress, -1)
        bad += check("Hello: autostart is a yes or no", typeof hello.autostart, "boolean")
        bad += check("Hello: upgradeAvailable gives a yes or no", typeof hello.upgradeAvailable(), "boolean")
        bad += check("Hello: updating needs the helper", hello.upgradeAvailable() && !hello.helperAvailable(), false)
        n += 10
        if (hello.tryAction === "") {
            win.finish(bad, n)
            return
        }
        // --try-action: one real action, through pkexec and the helper
        win.bad = bad
        win.n = n
        var a = hello.tryAction.split(":")
        console.log("trying: " + hello.tryAction)
        if (a[0] === "clean")
            hello.clean()
        else if (a[0] === "autoremove")
            hello.autoremove()
        else if (a[0] === "service" && a.length === 3)
            hello.setService(a[1], a[2] === "on")
        else {
            console.error("FAIL: unknown --try-action " + hello.tryAction)
            win.finish(bad + 1, n + 1)
            return
        }
        win.bad += check("the action: busy at once", hello.busy, true)
        win.bad += check("the action: says what it does", hello.status.length > 0, true)
        win.n += 2
        if (a[0] === "service")
            win.serviceWanted = a[2] === "on"
        actionTimeout.start()
    }

    property int bad: 0
    property int n: 0
    property var serviceWanted: undefined
    property var statuses: []

    function finish(bad, n) {
        console.log(bad === 0 ? "SELF-TEST OK: " + n + " checks" : "SELF-TEST FAILED: " + bad + " of " + n)
        Qt.exit(bad === 0 ? 0 : 1)
    }

    Connections {
        target: hello
        function onStatusChanged() {
            if (hello.status !== "" && win.statuses.indexOf(hello.status) < 0) {
                win.statuses.push(hello.status)
                console.log("status: " + hello.status + (hello.progress >= 0 ? " (" + Math.round(hello.progress * 100) + "%)" : ""))
            }
        }
        function onActionFinished(code, message) {
            actionTimeout.stop()
            console.log("finished: " + code + " " + message)
            win.bad += win.check("the action: finished with 0", code, 0)
            win.bad += win.check("the action: not busy afterwards", hello.busy, false)
            win.n += 2
            if (win.serviceWanted !== undefined) {
                var a = hello.tryAction.split(":")
                win.bad += win.check("the action: the service is " + a[2] + " now", hello.serviceEnabled(a[1]), win.serviceWanted)
                win.n += 1
            }
            win.finish(win.bad, win.n)
        }
    }
    Timer {
        id: actionTimeout
        interval: 300000
        onTriggered: {
            console.error("FAIL: the action did not finish in 5 minutes")
            win.finish(win.bad + 1, win.n + 1)
        }
    }
}
