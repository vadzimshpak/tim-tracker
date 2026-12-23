#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct WorkspaceId(pub u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ProjectId(pub u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TaskId(pub u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ItemId {
    Workspace(WorkspaceId),
    Project(ProjectId),
    Task(TaskId),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Currency {
    Usd,
    Eur,
    Gbp,
    Rub,
    Uah,
    Kzt,
    Pln,
}

impl Currency {
    pub const ALL: [Self; 7] = [
        Self::Usd,
        Self::Eur,
        Self::Gbp,
        Self::Rub,
        Self::Uah,
        Self::Kzt,
        Self::Pln,
    ];

    pub fn code(self) -> &'static str {
        match self {
            Self::Usd => "USD",
            Self::Eur => "EUR",
            Self::Gbp => "GBP",
            Self::Rub => "RUB",
            Self::Uah => "UAH",
            Self::Kzt => "KZT",
            Self::Pln => "PLN",
        }
    }

    pub fn symbol(self) -> &'static str {
        match self {
            Self::Usd => "$",
            Self::Eur => "\u{20ac}",
            Self::Gbp => "\u{a3}",
            Self::Rub => "\u{20bd}",
            Self::Uah => "\u{20b4}",
            Self::Kzt => "\u{20b8}",
            Self::Pln => "z\u{142}",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WorkspaceParams {
    rate: f64,
    currency: Currency,
}

impl Default for WorkspaceParams {
    fn default() -> Self {
        Self {
            rate: 20.,
            currency: Currency::Usd,
        }
    }
}

impl WorkspaceParams {
    pub const UNASSIGNED: Self = Self {
        rate: 0.,
        currency: Currency::Usd,
    };

    pub fn new(rate: f64, currency: Currency) -> Option<Self> {
        (rate.is_finite() && rate >= 0.).then_some(Self { rate, currency })
    }

    pub fn rate(&self) -> f64 {
        self.rate
    }

    pub fn currency(&self) -> Currency {
        self.currency
    }
}

#[test]
fn rates_must_be_finite_and_nonnegative() {
    for rate in [-1., f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert!(WorkspaceParams::new(rate, Currency::Usd).is_none());
    }
    assert!(WorkspaceParams::new(0., Currency::Eur).is_some());
}

#[derive(Default)]
pub enum ParamOverride<T> {
    #[default]
    Inherit,
    Custom(T),
}

impl<T: Copy> ParamOverride<T> {
    pub fn custom(&self) -> Option<T> {
        match self {
            Self::Inherit => None,
            Self::Custom(value) => Some(*value),
        }
    }
}

pub struct Workspace {
    pub id: WorkspaceId,
    pub title: String,
    pub params: WorkspaceParams,
}

pub struct Project {
    pub id: ProjectId,
    pub workspace_id: WorkspaceId,
    pub title: String,

    pub params: ParamOverride<WorkspaceParams>,
}

pub struct Task {
    pub id: TaskId,
    pub project_id: ProjectId,
    pub title: String,
    #[expect(dead_code, reason = "Task details are not yet displayed")]
    pub description: String,
    pub completed: bool,

    pub params: ParamOverride<WorkspaceParams>,
}
