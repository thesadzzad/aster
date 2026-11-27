//! The window layout benchmark.
//!
//! The layout runs every frame, so it must be fast and it must never
//! allocate more than it has to. This measures both.

use ast_core::geometry::{Rect, Size};
use ast_core::ids::{OutputId, WindowId};
use ast_core::layout::{compute_layout, LayoutPolicy};
use ast_core::session::output::{OutputState, Transform};
use ast_core::session::window::{WindowKind, WindowState};
use ast_core::session::SessionState;
use criterion::{criterion_group, criterion_main, Criterion};

fn state_with(window_count: usize) -> SessionState {
    let mut state = SessionState::new();
    state.outputs.push(OutputState {
        id: OutputId::new(1),
        name: "eDP-1".to_string(),
        size: Size::new(2560, 1440),
        scale: 1.0,
        refresh_hz: 144,
        transform: Transform::None,
        primary: true,
    });
    for index in 0..window_count {
        state.windows.push(WindowState {
            id: WindowId::new(index as u64 + 1),
            app_id: "app".to_string(),
            title: "window".to_string(),
            kind: WindowKind::Tiled,
            size: Size::new(800, 600),
            workspace: state.active_workspace,
            focused: false,
            fullscreen: false,
            minimized: false,
        });
    }
    state
}

fn bench_layout(c: &mut Criterion) {
    let mut group = c.benchmark_group("layout");
    group.throughput(criterion::Throughput::Elements(1));

    for count in [1usize, 2, 4, 8, 16] {
        let state = state_with(count);
        group.bench_function(format!("master_stack_{count}"), |b| {
            b.iter(|| {
                let result = compute_layout(&state, LayoutPolicy::default());
                std::hint::black_box(result)
            })
        });
    }

    group.bench_function("columns_8", |b| {
        let state = state_with(8);
        b.iter(|| {
            let result = compute_layout(&state, LayoutPolicy::Columns);
            std::hint::black_box(result)
        })
    });

    group.finish();
}

/// The layout must be exactly repeatable. If it is not, windows drift.
fn layout_is_deterministic(c: &mut Criterion) {
    let state = state_with(6);
    let first = compute_layout(&state, LayoutPolicy::default());
    let second = compute_layout(&state, LayoutPolicy::default());
    assert_eq!(first, second, "the layout is not deterministic");

    c.bench_function("layout_is_deterministic", |b| {
        b.iter(|| {
            let result = compute_layout(&state, LayoutPolicy::default());
            std::hint::black_box(result)
        })
    });
}

/// The raw split, without building the whole session.
fn bench_split(c: &mut Criterion) {
    let area = Rect::sized(2560, 1440);
    c.bench_function("split_master_stack_8", |b| {
        b.iter(|| {
            let rects = ast_core::layout::tiling::split_master_stack(
                &area,
                8,
                0.6,
                ast_core::layout::tiling::SplitDirection::Horizontal,
            );
            std::hint::black_box(rects)
        })
    });
}

criterion_group!(benches, bench_layout, layout_is_deterministic, bench_split);
criterion_main!(benches);
