plugin_toolkit::instrument::bootstrap!();
use plugin_toolkit::plugin::PluginServer;

fn main() -> plugin_toolkit::anyhow::Result<()> {
    PluginServer::named("zigbee2mqtt", plugin_toolkit::plugin_version!())
        .service(zigbee2mqtt::Zigbee2mqttBackend::new("zigbee2mqtt"))
        .serve()
}
