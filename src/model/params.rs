use crate::model::{Currency, Money};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WorkspaceParams {
    pub hourly_rate: Money,
}

impl Default for WorkspaceParams {
    fn default() -> Self {
        Self {
            hourly_rate: Money::from_cents(2000, Currency::Usd),
        }
    }
}

impl WorkspaceParams {
    pub fn parse_rate(input: &str, currency: Currency) -> Option<Self> {
        Some(Self {
            hourly_rate: Money::parse_rate(input, currency)?,
        })
    }
}

#[derive(Clone, Default)]
pub enum ParamOverride<T> {
    #[default]
    Inherit,
    Custom(T),
}

impl<T: Copy> ParamOverride<T> {
    pub fn resolve(&self, parent: T) -> T {
        self.custom().unwrap_or(parent)
    }

    pub fn custom(&self) -> Option<T> {
        match self {
            Self::Inherit => None,
            Self::Custom(value) => Some(*value),
        }
    }
}
