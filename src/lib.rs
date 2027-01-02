use plugin_toolkit::service::{Runtime, ServiceBackend};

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

    fn runtimes(&self) -> Vec<Runtime> {
        vec![Runtime::Docker, Runtime::Podman, Runtime::Lxc]
    }

    fn default_port(&self) -> u16 {
        8080
    }

    fn data_paths(&self) -> Vec<String> {
        vec!["/config".to_owned()]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn declares_provider() {
        let b = Zigbee2mqttBackend::new("zigbee2mqtt");
        assert_eq!(b.provider(), "zigbee2mqtt");
        assert_eq!(b.data_paths(), vec!["/config".to_owned()]);
    }
}
