<p align="center">
  <img src="assets/icon-256.png" width="120" alt="zigbee2mqtt" />
</p>

# zigbee2mqtt

Zigbee2MQTT bridges Zigbee devices to MQTT, freeing them from proprietary hubs.

A first-party [orca](https://github.com/argyle-labs/orca) plugin (service-backend).

This repo is **self-contained** — the steps below run zigbee2mqtt **by hand, without orca**. orca automates exactly this (same image, ports, and data) through one generic surface.

---

## Run it without orca

### Docker Compose

```yaml
# compose.yml
services:
  zigbee2mqtt:
    image: koenkk/zigbee2mqtt:latest
    container_name: zigbee2mqtt
    restart: unless-stopped
    ports:
      - "8080:8080/tcp"   # web UI
    volumes:
      - ./data:/app/data
      - /run/udev:/run/udev:ro   # (also map your Zigbee USB coordinator via devices:)
```

```sh
docker compose up -d
```

For the full walkthrough (pinned image, named volumes, memory limit, log caps, coordinator passthrough), see **[docs/deploy-docker.md](docs/deploy-docker.md)**.

### Other runtimes

**Podman** — the compose above works with `podman compose up -d`, or run it directly:

```sh
podman run -d --name zigbee2mqtt --restart unless-stopped \
    -p 8080:8080/tcp \
    -v ./data:/app/data \
    -v /run/udev:/run/udev:ro \
    koenkk/zigbee2mqtt:latest
```

**LXC** — on a container-capable LXC (e.g. a Proxmox LXC with nesting enabled) run the same image via Docker/Podman as above, or install zigbee2mqtt from upstream directly on the guest: <https://www.zigbee2mqtt.io/>.

**VM** — install zigbee2mqtt from upstream (<https://www.zigbee2mqtt.io/>) or run the same container image inside the VM; expose port `8080`.

**Unraid** — add via *Community Applications*, or *Docker → Add Container* with image `koenkk/zigbee2mqtt:latest`, port `8080`, and the volume paths above.

### Dependencies

Requires an MQTT broker (see the `mqtt` plugin) and a supported Zigbee coordinator (USB) passed through to the container.

### Ports & data

| | |
|---|---|
| Default port | `8080` |
| Upstream | <https://www.zigbee2mqtt.io/> |
| Operator notes | [zigbee2mqtt.md](docs/zigbee2mqtt.md) |


### Backup & restore

Back up the config/data volume(s) above — that's the whole service state (stop the container first for a clean copy). Restore by putting them back and starting it.

> With orca this is **`service.backup` / `service.restore`** — location-agnostic (docker / podman / lxc / vm), one command regardless of where zigbee2mqtt runs. No per-service backup script.

## With orca

orca drives this plugin through the single generic `service.*` surface — no per-plugin tools:

```sh
orca service.deploy zigbee2mqtt      # render + launch on any supported runtime
orca service.status zigbee2mqtt      # health + rich diagnostics (typed payload) — planned
orca service.backup zigbee2mqtt      # location-agnostic backup (tar; PBS on Proxmox)
orca service.configure zigbee2mqtt   # apply config via the upstream API — planned
```

## Layout

- `src/` — the plugin (pure Rust): the `ServiceBackend` descriptor + `configure` / `status` (planned).
- `docs/` — standalone operator notes: [deploy-docker.md](docs/deploy-docker.md), [deploy-lxc.md](docs/deploy-lxc.md).
- [CAPABILITIES.md](CAPABILITIES.md) — the service-backend contract checklist.
- `assets/` — plugin icon.
