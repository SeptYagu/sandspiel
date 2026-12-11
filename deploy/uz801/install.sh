#!/bin/sh
set -eu
umask 022
test "$(id -u)" = 0
account=uz801-sandspiel
site=/srv/uz801-sandspiel
state=/var/lib/uz801-sandspiel
legacy=/srv/uz801-public-apps/sand
config=/opt/uz801-remote/public-apps.conf
revision=90100bcabbfab0adaaed16419a528f9dee8795a4
test -s "$legacy/index.html"
getent passwd "$account" >/dev/null || useradd --system --no-create-home --shell /usr/sbin/nologin "$account"
install -d -o "$account" -g "$account" -m 0755 "$site" "$site/releases" "$state"
if [ ! -L "$site/current" ]; then
  ln -s "$legacy" "$site/current"
  chown -h "$account:$account" "$site/current"
fi
tmp=$(mktemp)
trap 'rm -f "$tmp"' EXIT
curl --fail --silent --show-error --location --max-time 30 \
 "https://raw.githubusercontent.com/SeptYagu/sandspiel/$revision/deploy/uz801/pull-build.py" -o "$tmp"
python3 -c 'import ast,sys;ast.parse(open(sys.argv[1]).read())' "$tmp"
install -m 0755 "$tmp" /opt/uz801-remote/sandspiel-pull-build.py
cat > /etc/systemd/system/uz801-sandspiel.service <<'UNIT'
[Unit]
Description=Fetch prebuilt Sandspiel static releases from GitHub
Wants=network-online.target
After=network-online.target
[Service]
Type=oneshot
User=uz801-sandspiel
Group=uz801-sandspiel
UMask=0022
ExecStart=/usr/bin/python3 /opt/uz801-remote/sandspiel-pull-build.py
TimeoutStartSec=180
Nice=10
MemoryHigh=80M
MemoryMax=128M
NoNewPrivileges=yes
ProtectSystem=strict
ProtectHome=yes
PrivateTmp=yes
ReadWritePaths=/srv/uz801-sandspiel /var/lib/uz801-sandspiel
UNIT
cat > /etc/systemd/system/uz801-sandspiel.timer <<'UNIT'
[Unit]
Description=Check Sandspiel build branch every minute
[Timer]
OnBootSec=45s
OnUnitInactiveSec=60s
AccuracySec=5s
Unit=uz801-sandspiel.service
[Install]
WantedBy=timers.target
UNIT
if grep -qF "root $legacy;" "$config"; then
  backup="$config.before-sandspiel-auto-$(date -u +%Y%m%dT%H%M%SZ)"
  cp -p "$config" "$backup"
  sed -i "s@root $legacy;@root $site/current;@" "$config"
  if ! /opt/uz801-remote/nginx -t -p /run/uz801-remote -c /opt/uz801-remote/nginx.conf; then
    cp -p "$backup" "$config"
    exit 1
  fi
  if ! systemctl kill -s HUP --kill-whom=main uz801-remote.service; then
    cp -p "$backup" "$config"
    exit 1
  fi
  sleep 1
fi
curl --fail --silent --show-error --header=Host:sandspiel.yagu1.us.ci http://127.0.0.1:18766/ -o /dev/null
systemctl daemon-reload
systemctl enable --now uz801-sandspiel.timer
systemctl start uz801-sandspiel.service
systemctl status uz801-sandspiel.timer --no-pager
readlink "$site/current"
