pub(crate) fn advance_teleport_rand(state: &mut u32) -> u32 {
    *state = state.wrapping_mul(214_013).wrapping_add(2_531_011);
    (*state >> 16) & 0x7fff
}

pub(crate) fn initial_teleport_rand_state() -> u32 {
    let mut state = 0;
    for _ in 0..2000 {
        advance_teleport_rand(&mut state);
    }
    state
}
