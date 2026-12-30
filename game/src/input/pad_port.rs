//! Raw controller samples for live input and scripted playback.

/// XINPUT_GAMEPAD layout. Both sticks use positive Y for up.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sample {
    pub buttons: u16,
    pub lt: u8,
    pub rt: u8,
    pub lx: i16,
    pub ly: i16,
    pub rx: i16,
    pub ry: i16,
}

#[cfg(any(windows, test))]
#[repr(C)]
#[derive(Default)]
struct State {
    packet: u32,
    gamepad: Sample,
}

#[cfg(any(windows, test))]
fn read_ports(
    ports: [bool; 4],
    mut get_state: impl FnMut(u32, &mut State) -> u32,
) -> [Option<Sample>; 4] {
    std::array::from_fn(|i| {
        if !ports[i] {
            return None;
        }
        let mut state = State::default();
        (get_state(i as u32, &mut state) == 0).then_some(state.gamepad)
    })
}

/// Skipped ports return None without probing the device.
#[cfg(windows)]
pub(crate) fn poll(ports: [bool; 4]) -> [Option<Sample>; 4] {
    #[link(name = "xinput9_1_0")]
    unsafe extern "system" {
        fn XInputGetState(index: u32, state: *mut State) -> u32;
    }

    read_ports(ports, |index, state| {
        // SAFETY: The index is in 0..4 and the exclusive XINPUT_STATE
        // buffer remains valid for the duration of the synchronous call.
        unsafe { XInputGetState(index, state) }
    })
}

#[cfg(not(windows))]
pub(crate) fn poll(_ports: [bool; 4]) -> [Option<Sample>; 4] {
    [None; 4]
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::mem::{align_of, offset_of, size_of};

    #[test]
    fn xinput_layout_matches_the_native_state() {
        assert_eq!((size_of::<State>(), align_of::<State>()), (16, 4));
        assert_eq!(offset_of!(State, packet), 0);
        assert_eq!(offset_of!(State, gamepad), 4);
        assert_eq!((size_of::<Sample>(), align_of::<Sample>()), (12, 2));
        assert_eq!(offset_of!(Sample, buttons), 0);
        assert_eq!(offset_of!(Sample, lt), 2);
        assert_eq!(offset_of!(Sample, rt), 3);
        assert_eq!(offset_of!(Sample, lx), 4);
        assert_eq!(offset_of!(Sample, ly), 6);
        assert_eq!(offset_of!(Sample, rx), 8);
        assert_eq!(offset_of!(Sample, ry), 10);
    }

    #[test]
    fn polling_preserves_raw_input_and_skips_unrequested_ports() {
        let sample = Sample {
            buttons: 0x8011,
            lt: 1,
            rt: 255,
            lx: i16::MIN,
            ly: i16::MAX,
            rx: 42,
            ry: -91,
        };
        let mut probes = Vec::new();
        let ports = read_ports([true, false, true, true], |i, state| {
            probes.push(i);
            match i {
                0 => {
                    state.gamepad = sample;
                    1167 // ERROR_DEVICE_NOT_CONNECTED
                }
                2 => 0, // Connected and idle.
                3 => {
                    state.packet = u32::MAX;
                    state.gamepad = sample;
                    0
                }
                _ => unreachable!(),
            }
        });
        assert_eq!(probes, [0, 2, 3]);
        assert_eq!(ports, [None, None, Some(Sample::default()), Some(sample)]);
        assert_eq!(poll([false; 4]), [None; 4]);
    }
}
