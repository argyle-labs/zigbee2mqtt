//! zigbee2mqtt service backend — Zigbee-to-MQTT bridge.
//!
//! Implements `ServiceBackend` so the generic `service.*` tools
//! (deploy/backup/restore/configure/status/connect/sync) drive zigbee2mqtt. No
//! `#[orca_tool]`s — the only orca dep is `plugin-toolkit`. Modeled on the
//! nfs StorageBackend. See orca/docs/PLUGIN-PROGRAM.md.
#![allow(clippy::disallowed_types)]

use plugin_toolkit::service::{
    BoxFuture, Mount, Routes, Runtime, ServiceBackend, ServiceCapability, ServiceError,
    ServiceStatus, WorkloadSpec,
};

pub const ZIGBEE2MQTT_IMAGE: &str = "koenkk/zigbee2mqtt:2.11.0@sha256:f1f5195076d771727e9ff3db638de0f54d37969a66f317cd34624a7af5faf364";
pub const PORT: u16 = 8080;
pub const DATA_DIR: &str = "/app/data";

/// zigbee2mqtt backend. Holds only the provider name; per-instance address/creds
/// come from the instance id and `Routes` the generic `service.*` tools hand each op.
#[derive(Debug, Clone)]
pub struct Zigbee2mqttBackend {
    provider: &'static str,
}

impl Zigbee2mqttBackend {
    pub fn new(provider: &'static str) -> Self {
        Self { provider }
    }
}

impl ServiceBackend for Zigbee2mqttBackend {
    fn provider(&self) -> &str {
        self.provider
    }

    /// Runtimes zigbee2mqtt can be placed on. `service.deploy` hands the
    /// `workload_spec` below to a matching deploy target — this backend never
    /// drives pct/docker itself (that mechanic lives in the deploy-target domain).
    fn runtimes(&self) -> Vec<Runtime> {
        vec![Runtime::Docker, Runtime::Podman, Runtime::Lxc]
    }

    fn capabilities(&self) -> Vec<ServiceCapability> {
        vec![
            ServiceCapability::Deploy,
            ServiceCapability::Backup,
            ServiceCapability::Restore,
            ServiceCapability::Configure,
            ServiceCapability::Status,
        ]
    }

    fn default_port(&self) -> u16 {
        PORT
    }

    /// In-workload paths holding config/data. This is ALL zigbee2mqtt declares for
    /// backup — the generic pluggable backup (tar for containers/LXC, PBS for
    /// Proxmox guests when available) snapshots these. No backup/restore code
    /// here; those are inherited from ServiceBackend's defaults.
    fn data_paths(&self) -> Vec<String> {
        vec![DATA_DIR.to_string()]
    }

    fn workload_spec<'a>(
        &'a self,
        runtime: Runtime,
        instance: &'a str,
        routes: &'a Routes,
    ) -> BoxFuture<'a, Result<WorkloadSpec, ServiceError>> {
        Box::pin(async move {
            match runtime {
                Runtime::Docker | Runtime::Podman => Ok(WorkloadSpec {
                    name: instance.to_string(),
                    image: Some(ZIGBEE2MQTT_IMAGE.to_string()),
                    env: Vec::new(),
                    mounts: vec![Mount::volume(format!("{instance}-data"), DATA_DIR)],
                    ports: vec![format!("{}:{PORT}", routes.publish_port(PORT))],
                    loopback_publish: false,
                }),
                Runtime::Lxc | Runtime::Vm => Err(ServiceError::unimplemented(
                    "zigbee2mqtt.workload_spec (lxc/vm)",
                )),
            }
        })
    }

    fn configure<'a>(
        &'a self,
        _instance: &'a str,
        _routes: &'a Routes,
        _config: &'a str,
    ) -> BoxFuture<'a, Result<(), ServiceError>> {
        // TODO: apply zigbee2mqtt-specific config idempotently.
        Box::pin(async move { Err(ServiceError::unimplemented("zigbee2mqtt.configure")) })
    }

    fn status<'a>(
        &'a self,
        _instance: &'a str,
        _routes: &'a Routes,
    ) -> BoxFuture<'a, Result<ServiceStatus, ServiceError>> {
        // TODO: real health/diagnostics.
        Box::pin(async move { Err(ServiceError::unimplemented("zigbee2mqtt.status")) })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn declares_provider() {
        let b = Zigbee2mqttBackend::new("zigbee2mqtt");
        assert_eq!(b.provider(), "zigbee2mqtt");
    }

    #[tokio::test]
    async fn workload_spec_pins_image_ports_and_mounts() {
        let b = Zigbee2mqttBackend::new("zigbee2mqtt");
        let spec = b
            .workload_spec(Runtime::Docker, "zigbee2mqtt", &Routes::new())
            .await
            .unwrap();
        assert_eq!(spec.name, "zigbee2mqtt");
        assert_eq!(spec.image.as_deref(), Some(ZIGBEE2MQTT_IMAGE));
        assert!(ZIGBEE2MQTT_IMAGE.contains("@sha256:"));
        assert_eq!(spec.ports, vec!["8080:8080"]);
        let targets: Vec<&str> = spec.mounts.iter().map(|m| m.target.as_str()).collect();
        assert_eq!(targets, vec!["/app/data"]);
        for m in &spec.mounts {
            assert_eq!(format!("{:?}", m.kind), "Volume", "{m:?}");
            assert_eq!(m.validation_error(), None);
        }
        let sources: Vec<&str> = spec.mounts.iter().map(|m| m.source.as_str()).collect();
        assert_eq!(sources, vec!["zigbee2mqtt-data"]);
        assert_eq!(b.data_paths(), vec!["/app/data"]);
    }

    #[tokio::test]
    async fn workload_spec_lxc_and_vm_are_not_yet_implemented() {
        let b = Zigbee2mqttBackend::new("zigbee2mqtt");
        for runtime in [Runtime::Lxc, Runtime::Vm] {
            assert!(b
                .workload_spec(runtime, "zigbee2mqtt", &Routes::new())
                .await
                .is_err());
        }
    }
}
