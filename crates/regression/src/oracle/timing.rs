//! Generation-time clocks of the oracle (#866): the CPU time of the whole
//! process (`CLOCK_PROCESS_CPUTIME_ID`, through `cpu-time`: the workspace
//! forbids `unsafe`, so no direct `libc` call), so the rayon workers of a
//! parallel engine count, and the wall time next to it. Child processes
//! (the legacy binary) are not counted. The caller runs one case at a
//! time, or the cases' clocks overlap. The clock lives here because the
//! domain crates may not read one.

// Tier 3 and its tests only: the domain crates never read a clock.
#![allow(clippy::disallowed_methods)]

use std::time::{Duration, Instant};

use cpu_time::ProcessTime;

/// The CPU and wall time of one step.
#[derive(Clone, Copy, Debug)]
pub struct Timed {
    pub cpu: Duration,
    pub wall: Duration,
}

/// Runs `step` and times it on the process's CPU clock and the wall clock.
pub fn timed<T>(step: impl FnOnce() -> T) -> (T, Timed) {
    let (cpu, wall) = (ProcessTime::now(), Instant::now());
    let value = step();
    let timed = Timed {
        cpu: cpu.elapsed(),
        wall: wall.elapsed(),
    };
    (value, timed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_clock_advances_over_a_busy_loop() {
        let ((), timed) = timed(|| {
            let mut x = 0_u64;
            for i in 0..5_000_000_u64 {
                x = std::hint::black_box(x.wrapping_add(i));
            }
        });
        assert!(timed.cpu > Duration::ZERO);
        assert!(timed.wall > Duration::ZERO);
    }

    #[test]
    fn the_clock_counts_the_other_threads_of_the_process() {
        let spin = || {
            let mut x = 0_u64;
            for i in 0..20_000_000_u64 {
                x = std::hint::black_box(x.wrapping_add(i));
            }
        };
        // The calling thread only waits: a thread clock would stay near zero.
        let ((), timed) = timed(|| std::thread::spawn(spin).join().unwrap());
        assert!(
            timed.cpu * 2 > timed.wall,
            "cpu {:?}, wall {:?}",
            timed.cpu,
            timed.wall
        );
    }
}
