import QtQuick
import com.lunabsd.hello

Window {
    id: win
    width: 480
    height: 320
    visible: true
    title: "LunaBSD Hello (test build)"

    Probe { id: probe }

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
        console.log(bad === 0 ? "SELF-TEST OK: " + n + " checks" : "SELF-TEST FAILED: " + bad + " of " + n)
        Qt.exit(bad === 0 ? 0 : 1)
    }
}
