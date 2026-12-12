//! Time limits of the keyboard hook (SPEC 6, rules 2 and 6).

/// Windows passes a key on by itself when a hook has not answered within
/// its limit (300 ms by default). Past this age the shell no longer
/// corrects: the app may already have the key.
const LATE_MS: u32 = 200;

/// True when a key is too old to be corrected. `pressed` and `now` are
/// Windows tick counts, which wrap around every 49 days.
pub fn too_late(pressed: u32, now: u32) -> bool {
    let age = now.wrapping_sub(pressed);
    // A "negative" age is clock granularity, not a late key.
    age > LATE_MS && age < u32::MAX / 2
}

/// Rule 6: true when Windows has seen input that the hooks have not, which
/// means Windows removed them. `idle` is the time since that input: a key
/// that has only just arrived may still be on its way.
pub fn hook_lost(last_input: u32, last_hook: u32, now: u32) -> bool {
    let missed = last_input.wrapping_sub(last_hook);
    let idle = now.wrapping_sub(last_input);
    missed > 1000 && missed < u32::MAX / 2 && idle > 100 && idle < u32::MAX / 2
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn old_keys_are_not_corrected() {
        assert!(!too_late(1000, 1000));
        assert!(!too_late(1000, 1200));
        assert!(too_late(1000, 1201));
        assert!(!too_late(1010, 1000));
        assert!(too_late(u32::MAX - 100, 200));
    }

    #[test]
    fn a_silent_hook_is_noticed() {
        assert!(hook_lost(10_000, 5_000, 10_500));
        // The hook saw the latest input.
        assert!(!hook_lost(10_000, 10_000, 60_000));
        assert!(!hook_lost(10_000, 10_010, 60_000));
        // The first key after a pause, still on its way.
        assert!(!hook_lost(10_000, 5_000, 10_050));
    }
}
