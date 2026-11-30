#!/bin/sh
#
# tests/pkexec-test.sh - does pkexec on FreeBSD give each verb of one helper
# its own polkit action (org.freedesktop.policykit.exec.path + .argv1)?
# LunaBSD's root helper depends on it: allowing "install" must not allow
# anything else. FreeBSD, as root, on a throwaway machine (CI's VM): it adds
# a user, a helper and a policy.
set -u
H=/usr/local/libexec/lunabsd-pkexec-probe
P=/usr/local/share/polkit-1/actions/org.lunabsd.pkexec-probe.policy
pass=0 fail=0
ok() {
	if [ "$2" = "$3" ]; then echo "ok:   $1"; pass=$((pass + 1))
	else echo "FAIL: $1"; echo "  expected: $2"; echo "  got:      $3"; fail=$((fail + 1)); fi
}
info() { echo "info: $*"; }

info "polkit $(pkg query %v polkit), dbus $(pkg query %v dbus), pkexec $(ls -l /usr/local/bin/pkexec | awk '{ print $1, $3 }')"
mkdir -p "$(dirname "$H")"
printf '#!/bin/sh\necho "ran as $(id -un): $*"\n' > "$H"
chmod 755 "$H"
action() { # action ID ARGV1 ANSWER
	cat <<A
  <action id="org.lunabsd.pkexec-probe.$1">
    <description>probe $1</description>
    <message>probe $1</message>
    <defaults><allow_any>$3</allow_any><allow_inactive>$3</allow_inactive><allow_active>$3</allow_active></defaults>
    <annotate key="org.freedesktop.policykit.exec.path">$H</annotate>
    <annotate key="org.freedesktop.policykit.exec.argv1">$2</annotate>
  </action>
A
}
{
	echo '<?xml version="1.0" encoding="UTF-8"?>'
	echo '<!DOCTYPE policyconfig PUBLIC "-//freedesktop//DTD PolicyKit Policy Configuration 1.0//EN" "http://www.freedesktop.org/standards/PolicyKit/1/policyconfig.dtd">'
	echo '<policyconfig>'
	action allowed allowed yes
	action refused refused no
	echo '</policyconfig>'
} > "$P"

sysrc -q dbus_enable=YES > /dev/null
service dbus status > /dev/null 2>&1 || service dbus start > /dev/null 2>&1
sleep 1
service dbus status > /dev/null 2>&1; ok "the system bus runs" 0 $?
pw useradd probe -m -s /bin/sh 2> /dev/null || true

run() { su -m probe -c "pkexec $H $*" < /dev/null 2>&1; }
pkaction --action-id org.lunabsd.pkexec-probe.allowed --verbose 2>&1 | grep -E 'exec\.(path|argv1)' | sed 's/^/info:   /'

out=$(run allowed one); rc=$?
ok "the verb whose action allows it runs, as root" "0 ran as root: allowed one" "$rc $out"
out=$(run refused two); rc=$?
ok "the verb whose action says no is refused" refused "$([ "$rc" -ne 0 ] && echo refused || echo "ran: $out")"
info "  (pkexec said: $(echo "$out" | head -2 | tr '\n' ' '))"
out=$(run other three); rc=$?
ok "a verb with no action of its own is not run (pkexec's default asks an admin, and no agent is here)" refused "$([ "$rc" -ne 0 ] && echo refused || echo "ran: $out")"
info "  (pkexec said: $(echo "$out" | head -2 | tr '\n' ' '))"
# which action pkexec chose for each: polkit logs it, and pkcheck answers per action
pkcheck --action-id org.lunabsd.pkexec-probe.allowed --process $$ > /dev/null 2>&1; info "pkcheck allowed (as root): exit $?"

printf '\n%s passed, %s failed\n' "$pass" "$fail"
[ "$fail" -eq 0 ]
