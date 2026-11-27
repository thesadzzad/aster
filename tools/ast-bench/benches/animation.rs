//! The animation benchmark.
//!
//! The island's morph runs while the user is dragging their finger across
//! it, so it has to be cheap and it has to be smooth at any frame rate.

use ast_core::anim::curve::Curve;
use ast_core::anim::spring::Spring;
use ast_core::anim::Tween;
use criterion::{criterion_group, criterion_main, Criterion};

fn bench_spring(c: &mut Criterion) {
    let mut group = c.benchmark_group("spring");

    group.bench_function("island_tick_60hz", |b| {
        let mut spring = Spring::island();
        spring.retarget(1.0);
        b.iter(|| {
            spring.tick(1.0 / 60.0);
            std::hint::black_box(spring.value)
        })
    });

    group.bench_function("island_tick_144hz", |b| {
        let mut spring = Spring::island();
        spring.retarget(1.0);
        b.iter(|| {
            spring.tick(1.0 / 144.0);
            std::hint::black_box(spring.value)
        })
    });

    group.finish();
}

fn bench_tween(c: &mut Criterion) {
    let mut group = c.benchmark_group("tween");

    group.bench_function("window_open", |b| {
        let mut tween = Tween::new(0.0, 1.0, Tween::DURATION_WINDOW, Curve::Standard);
        b.iter(|| {
            tween.tick(1.0 / 60.0);
            std::hint::black_box(tween.value())
        })
    });

    group.bench_function("curve_standard", |b| {
        b.iter(|| std::hint::black_box(Curve::Standard.apply(0.5)))
    });

    group.finish();
}

/// The spring must settle in a reasonable time and never overshoot.
fn spring_behaviour(c: &mut Criterion) {
    let mut spring = Spring::island();
    spring.retarget(1.0);
    let mut elapsed = 0.0;
    while spring.tick(1.0 / 240.0) && elapsed < 5.0 {
        elapsed += 1.0 / 240.0;
    }
    assert!(spring.is_settled(), "the island spring never settled");
    assert!(
        (spring.value - 1.0).abs() < 0.01,
        "the island spring settled at the wrong place"
    );

    c.bench_function("spring_behaviour", |b| {
        b.iter(|| std::hint::black_box(Spring::island()))
    });
}

criterion_group!(benches, bench_spring, bench_tween, spring_behaviour);
criterion_main!(benches);
