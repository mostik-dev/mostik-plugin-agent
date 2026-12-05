//! «Агент», «Agent»: your agent in Telemost chats.
//!
//! A stub: the plugin has no commands yet.

use mostik_plugin_api::Manifest;
use mostik_plugin_api::guest::{Plugin, export_plugin};

struct Agent;

impl Plugin for Agent {
    fn manifest() -> Manifest {
        Manifest {
            id: "chats.agent".into(),
            name: "Agent".into(),
            version: env!("CARGO_PKG_VERSION").into(),
            description: "Your agent in chats.".into(),
            ..Manifest::default()
        }
    }
}

export_plugin!(Agent);
