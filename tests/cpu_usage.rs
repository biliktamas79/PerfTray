use perftray::cpu_usage::{CpuLoad, CpuTimes, CpuUsage, compute};

const LOGICAL_PROCESSORS: u64 = 16;
const ONE_SECOND: u64 = 10_000_000;
const INTERVAL: u64 = LOGICAL_PROCESSORS * ONE_SECOND;

/// Windows in samples, at one sample a second. 5 seconds is the default and the largest window.
const TWO_SECONDS: usize = 2;
const FIVE_SECONDS: usize = 5;

/// Counters of a machine that has run for some time, so that no test starts from zero.
const START: CpuTimes = CpuTimes {
    idle: 9_000_000_000,
    kernel: 12_000_000_000,
    user: 4_000_000_000,
};

/// The counters after an interval. Kernel time includes idle time, as in `GetSystemTimes`.
fn after(start: CpuTimes, idle: u64, kernel_busy: u64, user: u64) -> CpuTimes {
    CpuTimes {
        idle: start.idle + idle,
        kernel: start.kernel + idle + kernel_busy,
        user: start.user + user,
    }
}

/// One second with 4 of 16 logical processors busy: 1 in kernel mode and 3 in user mode.
fn four_of_sixteen_busy(start: CpuTimes) -> CpuTimes {
    after(start, 12 * ONE_SECOND, ONE_SECOND, 3 * ONE_SECOND)
}

/// One second with all 16 logical processors busy.
fn fully_busy(start: CpuTimes) -> CpuTimes {
    after(start, 0, 4 * ONE_SECOND, 12 * ONE_SECOND)
}

fn assert_close(actual: f64, expected: f64) {
    assert!((actual - expected).abs() < 1e-9, "expected {expected}%, got {actual}%");
}

fn assert_total(actual: Option<CpuLoad>, expected: f64) {
    let actual = actual.expect("the interval has a length, so compute must return a value");
    assert_close(actual.total(), expected);
}

/// A usage whose last value is 25%.
fn usage_at_25_percent() -> (CpuUsage, CpuTimes) {
    let mut usage = CpuUsage::new(FIVE_SECONDS, FIVE_SECONDS);
    usage.update(START);
    let current = four_of_sixteen_busy(START);
    assert_total(Some(usage.update(current)), 25.0);
    (usage, current)
}

#[test]
fn all_idle_interval_gives_0_percent() {
    assert_total(compute(START, after(START, INTERVAL, 0, 0)), 0.0);
}

#[test]
fn fully_busy_interval_gives_100_percent() {
    assert_total(compute(START, fully_busy(START)), 100.0);
}

#[test]
fn four_of_sixteen_logical_processors_busy_gives_25_percent() {
    assert_total(compute(START, four_of_sixteen_busy(START)), 25.0);
}

#[test]
fn zero_delta_keeps_the_last_value() {
    let (mut usage, current) = usage_at_25_percent();

    assert_eq!(compute(current, current), None);
    assert_total(Some(usage.update(current)), 25.0);
}

#[test]
fn negative_delta_keeps_the_last_value() {
    let (mut usage, current) = usage_at_25_percent();
    let earlier = CpuTimes {
        idle: current.idle - ONE_SECOND,
        kernel: current.kernel - 2 * ONE_SECOND,
        user: current.user - ONE_SECOND,
    };

    assert_eq!(compute(current, earlier), None);
    assert_total(Some(usage.update(earlier)), 25.0);
}

#[test]
fn busy_time_splits_into_kernel_and_user_parts() {
    let load = compute(START, four_of_sixteen_busy(START)).expect("the interval has a length");

    assert_close(load.kernel, 6.25);
    assert_close(load.user, 18.75);
}

#[test]
fn five_second_window_averages_a_one_second_spike_until_it_leaves() {
    let mut usage = CpuUsage::new(FIVE_SECONDS, FIVE_SECONDS);
    let mut times = START;
    usage.update(times);
    for _ in 0..4 {
        times = four_of_sixteen_busy(times);
        usage.update(times);
    }

    times = fully_busy(times);
    assert_close(usage.update(times).total(), 40.0);

    let mut load = CpuLoad::default();
    for _ in 0..FIVE_SECONDS {
        times = four_of_sixteen_busy(times);
        load = usage.update(times);
    }
    assert_close(load.total(), 25.0);
}

#[test]
fn changing_the_window_gives_the_new_value_at_once() {
    let mut usage = CpuUsage::new(TWO_SECONDS, FIVE_SECONDS);
    let mut times = START;
    usage.update(times);
    for _ in 0..3 {
        times = fully_busy(times);
        usage.update(times);
    }
    for _ in 0..2 {
        times = four_of_sixteen_busy(times);
        usage.update(times);
    }

    assert_close(usage.set_window(FIVE_SECONDS).total(), (3.0 * 100.0 + 2.0 * 25.0) / 5.0);
    assert_close(usage.set_window(TWO_SECONDS).total(), 25.0);
}
