//! arabic-fix: a packet mod that reshapes incoming Arabic chat text for
//! Minecraft's LTR renderer.
//!
//! Bedrock sends chat as logical-order UTF-8, but the client renders it
//! left-to-right with no contextual shaping, so Arabic appears reversed and
//! disconnected. This mod rewrites server-to-client `Text` packets only —
//! outgoing messages stay logical-order so other clients render them
//! correctly.

mod packet;
mod shaping;

use mod_api::packet_mod::cinnabar::extension::packet_relay::{
    Direction, Outbound, SessionIdentity, SessionPack,
};

struct ArabicFix;

impl mod_api::packet_mod::Guest for ArabicFix {
    fn start(
        _identity: SessionIdentity,
        _client_data: String,
        _startup: Vec<u8>,
    ) -> Result<Vec<SessionPack>, String> {
        Ok(Vec::new())
    }

    fn on_batch(
        direction: Direction,
        batch: Vec<u8>,
    ) -> Result<Option<Vec<u8>>, String> {
        // Only incoming traffic is reshaped: the client renders LTR with no
        // shaping, while outgoing text must stay logical-order UTF-8 so
        // bidi-aware servers and clients receive normal Arabic.
        if matches!(direction, Direction::FromClient) {
            return Ok(None);
        }
        Ok(packet::process_batch(&batch))
    }

    fn tick() -> Result<Outbound, String> {
        Ok(Outbound {
            to_client: Vec::new(),
            to_server: Vec::new(),
        })
    }

    fn stop() {}
}

mod_api::packet_mod::export_packet_mod!(ArabicFix with_types_in mod_api::packet_mod);
