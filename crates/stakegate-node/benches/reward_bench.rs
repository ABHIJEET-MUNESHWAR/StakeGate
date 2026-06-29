//! Criterion benchmark: per-epoch reward split. O(1) integer math.

use criterion::{criterion_group, criterion_main, Criterion};
use stakegate_core::epoch_rewards;
use stakegate_types::Bps;

fn bench_rewards(c: &mut Criterion) {
    c.bench_function("epoch_rewards", |b| {
        b.iter(|| {
            epoch_rewards(
                std::hint::black_box(1),
                std::hint::black_box(365_000_000),
                std::hint::black_box(500),
                Bps::new(500),
                Bps::new(9_900),
            )
        });
    });
}

criterion_group!(benches, bench_rewards);
criterion_main!(benches);
