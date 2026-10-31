// Part of the APK.audio project — http://APK.audio — made by Anthony Kuzub
// MIT Licence. Free, for everyone, for ever. Full text in LICENSE at the root.
//! The one file that knows the metronome talks MQTT.
//!
//! main.rs schedules tiers and reads switches; every topic, QoS and retain
//! choice is here (audit 2026-10-30 #5). The documents themselves are pure
//! functions in tiers.rs, so this file is only the wire.
//!
//! RETENTION BY MEANING: a GO is an event (QoS 0, never retained — a retained
//! GO would fire every late joiner at once); Status and Tiers are state
//! (retained); the Enable switches are retained by whoever writes them.

use std::time::Duration;

use rumqttc::{AsyncClient, EventLoop, LastWill, MqttOptions, QoS};
use serde_json::json;

/// The topics under one root.
#[derive(Debug, Clone)]
pub struct Topics {
    pub root: String,
}

impl Topics {
    pub fn new(root: &str) -> Self {
        Self { root: root.trim_end_matches('/').to_string() }
    }
    /// `<root>/<Tier>` — the GO events.
    pub fn tier(&self, name: &str) -> String {
        format!("{}/{name}", self.root)
    }
    /// `<root>/Status` — retained, and the connection's last will.
    pub fn status(&self) -> String {
        format!("{}/Status", self.root)
    }
    /// `<root>/Tiers` — the retained tier table (one source, tiers.json).
    pub fn table(&self) -> String {
        format!("{}/Tiers", self.root)
    }
    /// `<root>/Enable/+` — the retained switches the Missions panel writes.
    pub fn enable_filter(&self) -> String {
        format!("{}/Enable/+", self.root)
    }
}

/// The session options: keep-alive, credentials (contracts' broker_auth), and
/// the will on the Status topic — a metronome that has stopped says so where it
/// says it is running.
pub fn options(client_id: &str, host: &str, port: u16, topics: &Topics) -> MqttOptions {
    let mut opts = MqttOptions::new(client_id, host, port);
    opts.set_keep_alive(Duration::from_secs(15));
    if let Some((username, password)) = apkaudio_contracts::broker_auth::credentials() {
        opts.set_credentials(username, password);
    }
    // The fast tiers can queue faster than a stalled socket drains; a late GO
    // is worse than no GO, so a long stall drops beats.
    opts.set_max_packet_size(16 * 1024, 16 * 1024);
    opts.set_last_will(LastWill::new(
        topics.status(),
        json!({ "status": "offline", "root": topics.root }).to_string(),
        QoS::AtLeastOnce,
        true,
    ));
    opts
}

/// Open the session (nothing is on the wire until the event loop is polled).
pub fn connect(client_id: &str, host: &str, port: u16, topics: &Topics) -> (AsyncClient, EventLoop) {
    AsyncClient::new(options(client_id, host, port, topics), 4096)
}

/// Subscribe to a filter, at least once.
pub async fn subscribe(client: &AsyncClient, filter: &str) {
    let _ = client.subscribe(filter, QoS::AtLeastOnce).await;
}

/// A GO: QoS 0, not retained, dropped rather than queued when the socket is full.
pub fn beat(client: &AsyncClient, topic: &str, payload: String) {
    let _ = client.try_publish(topic, QoS::AtMostOnce, false, payload);
}

/// A state document (Status, Tiers, the agent row): QoS 1, retained.
pub fn retain(client: &AsyncClient, topic: &str, payload: impl Into<Vec<u8>>) {
    let _ = client.try_publish(topic, QoS::AtLeastOnce, true, payload.into());
}

/// An answer (the self-test mailbox): QoS 1, retain as the caller says.
pub fn answer(client: &AsyncClient, topic: String, body: impl Into<Vec<u8>>, retain: bool) {
    let _ = client.try_publish(topic, QoS::AtLeastOnce, retain, body.into());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_topic_hangs_off_the_root() {
        let t = Topics::new("APK.audio/System/Missions/Timer/Heartbeat/");
        assert_eq!(t.tier("Beat"), "APK.audio/System/Missions/Timer/Heartbeat/Beat");
        assert_eq!(t.status(), "APK.audio/System/Missions/Timer/Heartbeat/Status");
        assert_eq!(t.table(), "APK.audio/System/Missions/Timer/Heartbeat/Tiers");
        assert_eq!(t.enable_filter(), "APK.audio/System/Missions/Timer/Heartbeat/Enable/+");
    }

    /// `Tiers` must not collide with a tier name, or the shell would read the
    /// table as a GO on a tier.
    #[test]
    fn the_table_topic_is_not_a_tier() {
        assert!(crate::tiers::index_of(crate::tiers::tiers(), "Tiers").is_none());
        assert!(crate::tiers::index_of(crate::tiers::tiers(), "Status").is_none());
    }
}
