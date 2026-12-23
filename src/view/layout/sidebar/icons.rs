use rune::Icon;

pub(super) static TOGGLE: Icon = Icon {
    name: "nav-toggle",
    view: 16.,
    body: r#"<rect x="1" y="2" width="14" height="12" rx="2.5" fill="none" stroke="currentColor" stroke-width="1.8"/>
        <path d="M5.5 2v12" stroke="currentColor" stroke-width="1.8"/>
        <path d="M2 4Q2 3 3 3H5V13H3Q2 13 2 12Z" fill="currentColor" fill-opacity=".4"/>"#,
};

pub(super) static REPORTS: Icon = Icon {
    name: "nav-reports",
    view: 16.,
    body: r#"<g fill="currentColor">
        <rect x=".5" y="9" width="4" height="6" rx="1.2" fill-opacity=".65"/>
        <rect x="6" y="5" width="4" height="10" rx="1.2" fill-opacity=".85"/>
        <rect x="11.5" y="1" width="4" height="14" rx="1.2"/>
    </g>"#,
};

pub(super) static DASHBOARD: Icon = Icon {
    name: "nav-dashboard",
    view: 16.,
    body: r#"<g fill="currentColor">
        <rect x="0.5" y="0.5" width="6.5" height="8.5" rx="1.5"/>
        <rect x="9" y="0.5" width="6.5" height="5" rx="1.5"/>
        <rect x="0.5" y="11" width="6.5" height="4.5" rx="1.5"/>
        <rect x="9" y="7.5" width="6.5" height="8" rx="1.5"/>
    </g>"#,
};

pub(super) static TODAY: Icon = Icon {
    name: "nav-today",
    view: 16.,
    body: r#"<circle cx="8" cy="8" r="6.7" fill="currentColor" fill-opacity=".18" stroke="currentColor" stroke-width="2"/>
        <path d="M8 4.2V8l2.8 1.8" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub(super) static PROJECTS: Icon = Icon {
    name: "nav-projects",
    view: 16.,
    body: r#"<path fill="currentColor" fill-opacity=".58" d="M0 12V3.5Q0 1.5 2 1.5H6L8 3.5H14Q16 3.5 16 5.5V12Z"/>
        <path fill="currentColor" d="M0 6H16V12.5Q16 14.5 14 14.5H2Q0 14.5 0 12.5Z"/>"#,
};

pub(super) static SETTINGS: Icon = Icon {
    name: "nav-settings",
    view: 16.,
    body: r#"<path d="M1 4h14M1 12h14" stroke="currentColor" stroke-width="2" stroke-linecap="round"/>
        <circle cx="5" cy="4" r="3" fill="currentColor"/>
        <circle cx="11" cy="12" r="3" fill="currentColor"/>"#,
};
