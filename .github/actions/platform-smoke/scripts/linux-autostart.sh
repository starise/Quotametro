#!/usr/bin/env bash
# Upgrades a launch-at-login entry written by 0.2.0, then starts it as a desktop session would.
set -euo pipefail

appimage="$(realpath "${1:?AppImage is required}")"
test -x "${appimage}"
export QUOTAMETRO_SMOKE_APPIMAGE="${appimage}"

xvfb-run -a dbus-run-session -- bash -euo pipefail -c '
  runner_temp="${RUNNER_TEMP:-${TMPDIR:-/tmp}}"
  export HOME
  HOME="$(mktemp -d "${runner_temp}/quotametro-autostart home.XXXXXX")"
  export XDG_CONFIG_HOME="${HOME}/xdg"
  export XDG_STATE_HOME="${HOME}/state"
  export XDG_CURRENT_DESKTOP="ubuntu:GNOME"
  export XDG_SESSION_TYPE="x11"
  export QUOTAMETRO_LINUX_TRAY_HOST="unavailable"
  appimage="${HOME}/Quotametro.AppImage"
  cp "${QUOTAMETRO_SMOKE_APPIMAGE}" "${appimage}"
  runtime_log="${XDG_STATE_HOME}/quotametro/logs/quotametro.log"
  stdio_log="${HOME}/stdio.log"
  entry="${XDG_CONFIG_HOME}/autostart/com.andreabrandi.quotametro.desktop"
  mkdir -p "$(dirname "${entry}")"
  cat >"${entry}" <<ENTRY
[Desktop Entry]
Type=Application
Name=Quotametro
Exec="/tmp/.mount_QuotamOld123/usr/bin/quotametro"
Terminal=false
ENTRY

  app_processes() { pgrep --session "$(ps -o sid= -p $$ | tr -d " ")" --exact quotametro; }
  fail() {
    echo "$1" >&2
    cat "${entry}" "${stdio_log}" "${runtime_log}" >&2 || true
    exit 1
  }
  wait_for_startup() {
    for _ in $(seq 1 30); do
      if grep -Fqs "Quotametro startup completed" "${runtime_log}" && app_processes >/dev/null; then
        return
      fi
      sleep 1
    done
    fail "Quotametro did not start $1."
  }
  stop_app() {
    app_processes | xargs --no-run-if-empty kill || true
    for _ in $(seq 1 20); do
      app_processes >/dev/null || return 0
      sleep 1
    done
    fail "Quotametro did not stop."
  }
  trap "app_processes | xargs --no-run-if-empty kill || true" EXIT

  "${appimage}" >"${stdio_log}" 2>&1 &
  wait_for_startup "from the AppImage"
  grep -Fxq "Exec=\"${appimage}\"" "${entry}" \
    || fail "The launch at login entry does not start the AppImage file."
  stop_app

  # GLib parses `Exec` as GNOME does at login.
  rm "${runtime_log}"
  gio launch "${entry}" >"${stdio_log}" 2>&1
  wait_for_startup "from the launch at login entry"
  stop_app
'
