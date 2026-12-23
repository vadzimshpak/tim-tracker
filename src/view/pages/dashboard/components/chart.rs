use crate::model::Currency;
use crate::state::State;
use crate::viewmodel::dashboard::{DashboardViewModel, Grouping, PeriodStats};
use rune::{Color, El, Shape, canvas, el, text};
use rune::{Curve, Easing, TextStyle, Tx, col, row};
use rune_kit::Kit;
use rust_decimal::{Decimal, prelude::ToPrimitive};

const HEIGHT: f32 = 180.;
const STEPS: u32 = 4;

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
    let height = (fraction * HEIGHT).clamp(1., HEIGHT);
    shape.rounded_rect(
        [x, HEIGHT - height, width, height],
        3_f32.min(width / 2.).min(height / 2.),
        color,
    )
}

pub(crate) fn chart(stats: &[PeriodStats], vm: &DashboardViewModel, k: &Kit) -> El {
    let width = vm.chart_width;
    el().key("dashboard-chart")
        .w_full()
        .h(HEIGHT + 48.)
        .clip_soft(0.)
        .on_layout(|s: &mut State, [_, _, w, _]| s.dashboard.chart_width = w)
        .children((width > 90.).then(|| plot(stats, vm, earnings_color(), tasks_color(), k)))
}

fn earnings_color() -> Color {
    Color::srgb(0x43D69C)
}
fn tasks_color() -> Color {
    Color::srgb(0x73ABFF)
}

pub(crate) fn metrics((amount, count): (Decimal, u64), currency: Currency, k: &Kit) -> El {
    row()
        .key("dashboard-metrics")
        .gap(24.)
        .child(metric(
            "Earnings",
            format!("{}{amount:.2}", currency.symbol()),
            earnings_color(),
            k,
        ))
        .child(metric("Tasks done", count.to_string(), tasks_color(), k))
}

fn metric(title: &str, value: String, color: Color, k: &Kit) -> El {
    col()
        .w(98.)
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
    stats: &[PeriodStats],
    vm: &DashboardViewModel,
    earnings: Color,
    tasks: Color,
    k: &Kit,
) -> El {
    const LEFT: f32 = 50.;
    let (usd_step, task_step, format) = match vm.grouping {
        Grouping::Days => (50, 2, "%b %-d"),
        Grouping::Months => (1000, 30, "%b"),
        Grouping::Years => (10000, 300, "%Y"),
    };
    let currency = vm.currency(stats);
    let width = vm.chart_width;
    let hovered = vm.hovered_index.filter(|&index| index < stats.len());
    let mut pairs = Vec::with_capacity(stats.len());
    let right = width - 36.;
    let step = (right - LEFT) / stats.len() as f32;
    let mut shape = Shape::with_capacity(STEPS as usize + 1);
    let mut labels = Vec::new();
    for i in 0..=STEPS {
        let y = HEIGHT * (1. - i as f32 / STEPS as f32);
        shape = shape.rect([LEFT, y, right - LEFT, 1.], k.c.text_muted.alpha(0.16));
        labels.push(
            label(
                k,
                if usd_step >= 1000 && i > 0 {
                    format!("{}{}k", currency.symbol(), i * usd_step / 1000)
                } else {
                    format!("{}{}", currency.symbol(), i * usd_step)
                },
                24.,
                y,
                earnings,
            )
            .key(format!("usd-{i}")),
        );
        labels.push(
            label(k, (i * task_step).to_string(), width - 18., y, tasks).key(format!("tasks-{i}")),
        );
    }
    let bar_width = (step * 0.34).min(24.);
    let gap = (step * 0.08).min(4.);
    let stride = (LABEL_WIDTH / step).ceil() as usize;
    for (i, period) in stats.iter().enumerate() {
        let x = LEFT + (i as f32 + 0.5) * step;
        let opacity = if hovered.is_some_and(|index| index != i) {
            0.12
        } else {
            1.
        };
        let usd_height =
            period.work.amount(currency).to_f32().unwrap_or_default() / (STEPS * usd_step) as f32;
        let task_height = period.tasks as f32 / (STEPS * task_step) as f32;
        let pair = bar(
            Shape::with_capacity(2),
            step / 2. - gap / 2. - bar_width,
            bar_width,
            usd_height,
            earnings,
        );
        let pair = bar(pair, step / 2. + gap / 2., bar_width, task_height, tasks);
        pairs.push(
            canvas(pair)
                .key(format!("bars-{i}"))
                .absolute(LEFT + i as f32 * step, 0.)
                .size(step, HEIGHT)
                .opacity(opacity)
                .opacity_motion(Curve::tween(0.16, Easing::EASE_OUT)),
        );

        let show_date = hovered.map_or_else(
            || (stats.len() - 1 - i).is_multiple_of(stride),
            |index| index == i,
        );
        labels.push(
            label(
                k,
                period.date.format(format).to_string(),
                x,
                HEIGHT + 20.,
                if hovered == Some(i) {
                    k.c.text_base
                } else {
                    k.c.text_muted
                },
            )
            .key(format!("date-{i}"))
            .opacity(if show_date { 1. } else { 0. })
            .opacity_motion(Curve::tween(0.12, Easing::EASE_OUT)),
        );
    }
    el().key("dashboard-plot")
        .absolute(0., 10.)
        .size(width, HEIGHT + 32.)
        .child(
            canvas(shape)
                .key("dashboard-bars")
                .absolute(0., 0.)
                .size(width, HEIGHT + 1.),
        )
        .children(labels)
        .children(pairs)
        .child(hover_area(LEFT, right - LEFT, stats.len()))
}

fn hover_area(left: f32, width: f32, count: usize) -> El {
    el().key("dashboard-hover")
        .absolute(left, 0.)
        .size(width, HEIGHT)
        .hit()
        .on_pointer_move_local(move |s: &mut State, event, tx: &mut Tx| {
            let index = ((event.x / width * count as f32) as usize).min(count - 1);
            if s.dashboard.hovered_index != Some(index) {
                s.dashboard.hovered_index = Some(index);
                tx.animated();
            }
        })
        .on_hover_change(|s: &mut State, inside, tx: &mut Tx| {
            if !inside && s.dashboard.hovered_index.take().is_some() {
                tx.animated();
            }
        })
}
