//! Sound cues. Silent for now, but every event already passes through here.
use crate::view::Happening;
use bevy::prelude::*;

pub fn play(mut happenings: MessageReader<Happening>) {
    for Happening { .. } in happenings.read() {}
}
