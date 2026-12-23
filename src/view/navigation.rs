#[derive(Debug, Default, PartialEq, Eq, Clone, Copy)]
pub enum Page {
    #[default]
    Dashboard,
    Today,
    Projects,
    Reports,
    Settings,
}
