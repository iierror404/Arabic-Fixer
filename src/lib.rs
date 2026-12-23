//! arabic-fix: a packet mod that reshapes Arabic chat text for Minecraft's LTR renderer.
//!
//! Bedrock sends chat as logical-order UTF-8, but the client renders it
//! left-to-right with no contextual shaping, so Arabic appears reversed and
//! disconnected. This mod rewrites `Text` packets in both directions,
//! replacing Arabic runs with pre-shaped presentation forms in visual order.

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
        let from_client = matches!(direction, Direction::FromClient);
        Ok(packet::process_batch(from_client, &batch))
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
