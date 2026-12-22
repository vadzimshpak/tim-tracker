pub enum Currency {
    USD,
}

pub struct WorkspaceParams {
    rate: f64,
    currency: Currency,
}

impl WorkspaceParams {
    pub fn new(rate: f64, currency: Currency) -> Self {
        Self { rate, currency }
    }

    pub fn rate(&self) -> f64 {
        self.rate
    }

    pub fn currency(&self) -> &Currency {
        &self.currency
    }
}

pub enum WorkspaceParamsMode {
    Inherit,
    Custom,
}

pub struct Workspace {
    pub title: String,
    pub projects: Vec<Project>,
    pub params: WorkspaceParams,
}

pub struct Project {
    pub workspace: Box<Workspace>,
    pub title: String,
    pub tasks: Vec<Task>,

    pub params: WorkspaceParams,
    pub params_mode: WorkspaceParamsMode,
}

pub struct Task {
    pub project: Box<Project>,
    pub title: String,
    pub description: String,

    pub params: WorkspaceParams,
    pub params_mode: WorkspaceParamsMode,
}
