use crate::state::State;
use crate::viewmodel::dashboard::{DailyStats, DashboardViewModel};
use rune::{Color, El, Shape, canvas, el, text};
use rune::{TextStyle, Tx, col, row};
use rune_kit::Kit;

const HEIGHT: f32 = 180.;
const STEPS: u32 = 4;
const USD_STEP: u32 = 50;
const TASK_STEP: u32 = 2;
const LABEL_WIDTH: f32 = 48.;

fn label(k: &Kit, value: String, x: f32, y: f32, color: Color) -> El {
    el().absolute(x - LABEL_WIDTH / 2., y - 9.)
        .size(LABEL_WIDTH, 18.)
        .center()
        .child(text(value).font(k.ty.small).color(color))
}

fn bar(shape: Shape, x: f32, width: f32, fraction: f32, color: Color) -> Shape {
    if fraction <= 0. {
        return shape;
    }
    let height = (fraction * HEIGHT).max(1.);
    shape.rounded_rect(
        [x, HEIGHT - height, width, height],
        3_f32.min(width / 2.).min(height / 2.),
        color,
    )
}

pub(crate) fn chart(days: &[DailyStats], vm: &DashboardViewModel, k: &Kit) -> El {
    let width = vm.chart_width;
    let earnings = Color::srgb(0x43D69C);
    let tasks = Color::srgb(0x73ABFF);
    let (usd, count) = DailyStats::totals(days);
    col()
        .w_full()
        .gap(20.)
        .child(
            row()
                .w_full()
                .gap(24.)
                .child(metric("Earnings", format!("${usd}"), earnings, k))
                .child(metric("Tasks done", count.to_string(), tasks, k)),
        )
        .child(
            el().key("daily-chart")
                .w_full()
                .h(HEIGHT + 48.)
                .clip_soft(0.)
                .on_layout(|s: &mut State, [_, _, w, _]| s.dashboard.chart_width = w)
                .children((width > 80.).then(|| plot(days, vm, earnings, tasks, k))),
        )
}

fn metric(title: &str, value: String, color: Color, k: &Kit) -> El {
    col()
        .gap(4.)
        .child(
            row()
                .items_center()
                .gap(6.)
                .child(el().size(8., 8.).radius(2.).fill(color))
                .child(text(title).font(k.ty.small).color(k.c.text_muted)),
        )
        .child(text(value).font(TextStyle::new(22., 600.)).color(color))
}

fn plot(
    days: &[DailyStats],
    vm: &DashboardViewModel,
    earnings: Color,
    tasks: Color,
    k: &Kit,
) -> El {
    const LEFT: f32 = 44.;
    let width = vm.chart_width;
    let hovered = vm.hovered_day.filter(|&index| index < days.len());
    let mut targets = Vec::new();
    let right = width - 26.;
    let step = (right - LEFT) / days.len() as f32;
    let mut shape = Shape::with_capacity(days.len() * 2 + 5);
    let mut labels = Vec::new();
    for i in 0..=STEPS {
        let y = HEIGHT * (1. - i as f32 / STEPS as f32);
        shape = shape.rect([LEFT, y, right - LEFT, 1.], k.c.text_muted.alpha(0.16));
        labels
            .push(label(k, format!("${}", i * USD_STEP), 21., y, earnings).key(format!("usd-{i}")));
        labels.push(
            label(k, (i * TASK_STEP).to_string(), width - 12., y, tasks).key(format!("tasks-{i}")),
        );
    }
    let bar_width = (step * 0.34).min(24.);
    let gap = (step * 0.08).min(4.);
    let stride = (LABEL_WIDTH / step).ceil() as usize;
    for (i, day) in days.iter().enumerate() {
        let x = LEFT + (i as f32 + 0.5) * step;
        let opacity = if hovered.is_some_and(|index| index != i) {
            0.12
        } else {
            1.
        };
        let usd_height = day.usd as f32 / (STEPS * USD_STEP) as f32;
        let task_height = day.tasks as f32 / (STEPS * TASK_STEP) as f32;
        let height = HEIGHT * usd_height.max(task_height);
        if height > 0. {
            targets.push(hover_target(i, x, 2. * bar_width + gap, height));
        }
        shape = bar(
            shape,
            x - gap / 2. - bar_width,
            bar_width,
            usd_height,
            earnings.alpha(opacity),
        );
        shape = bar(
            shape,
            x + gap / 2.,
            bar_width,
            task_height,
            tasks.alpha(opacity),
        );
        if hovered.map_or_else(
            || (days.len() - 1 - i).is_multiple_of(stride),
            |index| index == i,
        ) {
            labels.push(
                label(
                    k,
                    day.date.format("%b %-d").to_string(),
                    x,
                    HEIGHT + 20.,
                    if hovered.is_some() {
                        k.c.text_base
                    } else {
                        k.c.text_muted
                    },
                )
                .key(format!("date-{i}")),
            );
        }
    }
    el().key("daily-plot")
        .absolute(0., 10.)
        .size(width, HEIGHT + 32.)
        .child(
            canvas(shape)
                .key("daily-bars")
                .absolute(0., 0.)
                .size(width, HEIGHT + 1.),
        )
        .children(labels)
        .children(targets)
}

fn hover_target(index: usize, x: f32, width: f32, height: f32) -> El {
    el().key(format!("bars-{index}"))
        .absolute(x - width / 2., HEIGHT - height)
        .size(width, height)
        .hit()
        .on_hover_change(move |s: &mut State, inside, tx: &mut Tx| {
            if inside {
                s.dashboard.hovered_day = Some(index);
            } else if s.dashboard.hovered_day == Some(index) {
                s.dashboard.hovered_day = None;
            }
            tx.instant();
        })
}
