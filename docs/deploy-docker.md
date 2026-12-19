# Zigbee2MQTT on Docker (USB coordinator passthrough)

A standalone deployment: Zigbee2MQTT in a **Docker** container (Podman works
the same with `podman compose`), bridging a USB Zigbee coordinator to an MQTT
broker. Nothing here needs orca.

> Placeholders: `<docker-host>` = the machine running Docker with the
> coordinator plugged in, `<ip>` = its LAN address, `<stack-dir>` = the
> directory holding `compose.yml`, `<mqtt-host>` = your Mosquitto broker,
> `<tz>` = your time zone (e.g. `Etc/UTC`).

- **Port**: 8080 (web UI / frontend)
- **Image**: `koenkk/zigbee2mqtt:2.11.0`, pinned by digest
- **Footprint**: 512 MiB memory limit
- **Hardware**: a USB Zigbee coordinator (Sonoff ZBDongle-E/P, ConBee II, etc.)
  on `<docker-host>`, passed into the container as `/dev/ttyUSB0`
- **Data**: one named volume on `<docker-host>`'s local disk, mounted at
  `/app/data`. Never put it on an NFS/SMB mount; the device database and
  coordinator backup are rewritten constantly.
- **Depends on**: an MQTT broker (see the `mqtt` plugin)

---

## Step 1 — Identify the coordinator on the host

```bash
ls -l /dev/serial/by-id/          # find the dongle's stable path
```

Use the `/dev/serial/by-id/...` path in the compose file — a bare
`/dev/ttyUSB0` can renumber across reboots and re-plugging. USB serial adapters
are character major 188.

## Step 2 — Write the compose file

`<stack-dir>/compose.yml`:

```yaml
services:
  zigbee2mqtt:
    image: koenkk/zigbee2mqtt:2.11.0@sha256:f1f5195076d771727e9ff3db638de0f54d37969a66f317cd34624a7af5faf364
    container_name: zigbee2mqtt
    restart: unless-stopped
    ports:
      - "<ip>:8080:8080/tcp"
    volumes:
      - zigbee2mqtt-data:/app/data
      - /run/udev:/run/udev:ro
    devices:
      - /dev/serial/by-id/<coordinator>:/dev/ttyUSB0
    environment:
      TZ: <tz>
    mem_limit: 512m
    logging:
      driver: json-file
      options:
        max-size: "10m"
        max-file: "3"

volumes:
  zigbee2mqtt-data:
```

If the broker runs in the same compose project, add `depends_on: [mqtt]` so
Zigbee2MQTT starts after it.

## Step 3 — Configure

Write `configuration.yaml` into the data volume before the first start:

```bash
cd <stack-dir>
docker compose run --rm --no-deps --entrypoint sh zigbee2mqtt -c 'cat > /app/data/configuration.yaml << EOF
mqtt:
  server: mqtt://<mqtt-host>:1883
  user: zigbee2mqtt
  password: <pass>
serial:
  port: /dev/ttyUSB0
frontend:
  port: 8080
EOF'
```

Set `serial.adapter` (`ember`, `zstack`, `deconz`) to match your dongle.

## Step 4 — Start

```bash
docker compose up -d
docker compose logs -f zigbee2mqtt   # wait for "Zigbee2MQTT started"
```

Open **http://<ip>:8080** and permit joins to pair devices.

## Backup & restore

The data volume is the whole service state (`configuration.yaml`,
`database.db`, `coordinator_backup.json`). Stop the container for a clean copy:

```bash
docker compose stop zigbee2mqtt
docker run --rm -v zigbee2mqtt-data:/d -v "$PWD":/out alpine \
  tar czf /out/z2m_$(date +%Y%m%d).tar.gz -C /d .
docker compose start zigbee2mqtt
```

## With orca

`orca service.deploy zigbee2mqtt --runtime docker` renders the image, the
published frontend port (bound to the instance's `lan_v4` address), and the
`data` named volume. orca's deploy spec does not yet carry the coordinator
device, the `/run/udev` mount, `TZ`, the memory limit, the broker dependency, or
the log caps above; `configuration.yaml` is written as in Step 3.

## Troubleshooting

**`/dev/ttyUSB0` missing in the container** — confirm the host path exists
(`ls -l /dev/serial/by-id/`) and that the `devices:` entry names it.

**Coordinator not responding** — only one process may hold the serial port;
make sure no other container or service (an old Z2M, a Home Assistant add-on)
has it open.

**Can't reach the broker** — check `mqtt.server`, the user/password, and that
`<mqtt-host>:1883` is reachable from `<docker-host>`.
