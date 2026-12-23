use rust_decimal::{Decimal, prelude::ToPrimitive};

pub(super) const STEPS: u32 = 4;

pub(super) struct Scale {
    step: Decimal,
}

impl Scale {
    pub fn new(max: Decimal, minimum: Decimal) -> Self {
        let target = max / Decimal::from(STEPS);
        let mut unit = minimum;
        while unit * Decimal::TEN < target {
            unit *= Decimal::TEN;
        }
        let step = [1, 2, 5, 10]
            .map(|n| unit * Decimal::from(n))
            .into_iter()
            .find(|step| *step >= target)
            .unwrap_or(unit * Decimal::TEN);
        Self { step }
    }

    pub fn fraction(&self, value: Decimal) -> f32 {
        (value / (self.step * Decimal::from(STEPS)))
            .to_f32()
            .unwrap_or_default()
    }

    pub fn label(&self, index: u32) -> String {
        let mut value = self.step * Decimal::from(index);
        let thousand = Decimal::from(1000);
        for suffix in ["", "k", "M", "B", "T"] {
            if value < thousand {
                return format!("{}{suffix}", value.normalize());
            }
            value /= thousand;
        }
        format!("{:e}", (self.step * Decimal::from(index)).normalize())
    }
}

#[test]
fn axes_cover_empty_fractional_and_large_series() {
    let cent = Decimal::new(1, 2);
    let tasks = Scale::new(Decimal::ZERO, Decimal::ONE);
    assert_eq!(tasks.label(1), "1");
    assert_eq!(tasks.fraction(Decimal::ZERO), 0.);
    let small = Scale::new(Decimal::new(7, 2), cent);
    assert_eq!(small.label(1), "0.02");
    assert_eq!(small.fraction(Decimal::new(7, 2)), 0.875);
    let large = Scale::new(Decimal::from(7_500_000), cent);
    assert_eq!(large.label(4), "8M");
    assert!(large.fraction(Decimal::from(7_500_000)) <= 1.);
}
