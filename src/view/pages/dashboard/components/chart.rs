use super::scale::{STEPS, Scale};
use crate::state::State;
use crate::viewmodel::dashboard::{DashboardViewModel, Grouping, PeriodStats};
use rune::{Color, El, Shape, canvas, el, text};
use rune::{Curve, Easing, TextStyle, Tx, col, row};
use rune_kit::Kit;
use rust_decimal::Decimal;

const HEIGHT: f32 = 180.;

const LABEL_WIDTH: f32 = 54.;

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
        .children((width > 100.).then(|| plot(stats, vm, k)))
}

fn metric_colors(grouping: Grouping) -> (Color, Color) {
    let (earnings, tasks) = match grouping {
        Grouping::Days => (0x43D69C, 0x73ABFF),
        Grouping::Months => (0xFFBD59, 0xB49AFF),
        Grouping::Years => (0xFF887C, 0x52D8E8),
    };
    (Color::srgb(earnings), Color::srgb(tasks))
}

pub(crate) fn metrics(
    vm: &DashboardViewModel,
    stats: &[PeriodStats],
    k: &Kit,
    overlays: &mut Vec<El>,
) -> El {
    let (amount, count) = vm.metrics(stats);
    let (earnings, tasks) = metric_colors(vm.grouping);
    let picker = (vm.currencies.len() > 1).then(|| currency_picker(vm, k, overlays));
    row()
        .key("dashboard-metrics")
        .flex_wrap()
        .min_w(0.)
        .gap(16.)
        .child(metric(
            "Earnings",
            format!("{}{amount:.2}", vm.currency().symbol()),
            earnings,
            picker,
            k,
        ))
        .child(metric("Tasks done", count.to_string(), tasks, None, k))
}

fn currency_picker(vm: &DashboardViewModel, k: &Kit, overlays: &mut Vec<El>) -> El {
    let codes: Vec<_> = vm.currencies.iter().map(|c| c.code()).collect();
    rune_kit::Select::new("dashboard-currency", &codes)
        .label("Earnings currency")
        .current(Some(vm.currency().code()))
        .open(vm.currency_open)
        .on_toggle(|s: &mut State| s.dashboard.currency_open = !s.dashboard.currency_open)
        .on_close(|s: &mut State| s.dashboard.currency_open = false)
        .on_choose(|s: &mut State, value, tx| {
            let vm = &mut s.dashboard;
            vm.selected_currency = vm.currencies.iter().copied().find(|c| c.code() == value);
            vm.currency_open = false;
            tx.instant();
        })
        .build(k, overlays)
}

fn metric(title: &str, value: String, color: Color, picker: Option<El>, k: &Kit) -> El {
    col()
        .min_w(if picker.is_some() { 136. } else { 86. })
        .gap(4.)
        .child(
            row()
                .h(24.)
                .items_center()
                .gap(6.)
                .child(el().size(8., 8.).radius(2.).fill(color))
                .child(text(title).font(k.ty.small).color(k.c.text_muted))
                .children(picker),
        )
        .child(text(value).font(TextStyle::new(22., 600.)).color(color))
}

fn plot(stats: &[PeriodStats], vm: &DashboardViewModel, k: &Kit) -> El {
    const LEFT: f32 = 56.;
    let (earnings, tasks) = metric_colors(vm.grouping);
    let format = match vm.grouping {
        Grouping::Days => "%b %-d",
        Grouping::Months => "%b",
        Grouping::Years => "%Y",
    };
    let currency = vm.currency();
    let money_axis = Scale::new(
        stats
            .iter()
            .map(|p| p.work.amount(currency))
            .max()
            .unwrap_or_default(),
        Decimal::new(1, 2),
    );
    let task_axis = Scale::new(
        stats
            .iter()
            .map(|p| Decimal::from(p.tasks))
            .max()
            .unwrap_or_default(),
        Decimal::ONE,
    );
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
                format!("{}{}", currency.symbol(), money_axis.label(i)),
                27.,
                y,
                earnings,
            )
            .key(format!("earnings-{i}")),
        );
        labels.push(label(k, task_axis.label(i), width - 18., y, tasks).key(format!("tasks-{i}")));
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
        let earnings_height = money_axis.fraction(period.work.amount(currency));
        let task_height = task_axis.fraction(Decimal::from(period.tasks));
        let pair = bar(
            Shape::with_capacity(2),
            step / 2. - gap / 2. - bar_width,
            bar_width,
            earnings_height,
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
        .child(hover_area(LEFT, right - LEFT, stats, vm.grouping))
}

fn hover_area(left: f32, width: f32, stats: &[PeriodStats], grouping: Grouping) -> El {
    let count = stats.len();
    let step = width / count as f32;
    el().key("dashboard-hover")
        .absolute(left, 0.)
        .size(width, HEIGHT)
        .hit()
        .children(
            stats
                .iter()
                .enumerate()
                .filter(|_| grouping == Grouping::Days)
                .map(|(i, entry)| {
                    let date = entry.date;
                    el().key(format!("open-day-{date}"))
                        .absolute(i as f32 * step, 0.)
                        .size(step, HEIGHT)
                        .cursor(rune::Cursor::Pointer)
                        .role("button")
                        .label(date.to_string())
                        .on_press(move |s: &mut State, tx: &mut Tx| {
                            s.show_day(date);
                            tx.instant();
                        })
                }),
        )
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
