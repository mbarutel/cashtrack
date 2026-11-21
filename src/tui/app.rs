use anyhow::Result;
use chrono::{Local, NaiveDate};
use ratatui::widgets::TableState;

use crate::{
    models::{DateRange, Report, TimePeriod, Transaction},
    services, State,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    Transactions,
    Report,
}

impl Screen {
    pub const ALL: [Screen; 2] = [Screen::Report, Screen::Transactions];

    pub fn title(self) -> &'static str {
        match self {
            Screen::Report => "Report",
            Screen::Transactions => "Transactions",
        }
    }

    pub fn next(self) -> Screen {
        match self {
            Screen::Report => Screen::Transactions,
            Screen::Transactions => Screen::Report,
        }
    }
}

// pub struct App {
//     pub today: NaiveDate,
//     pub period: TimePeriod,
//     pub range: Option<DateRange>,
//     pub rows: Vec<Transaction>,
//     pub table: TableState,
//     pub should_quit: bool,
// }
pub struct App {
    pub today: NaiveDate,
    pub screen: Screen,
    pub period: TimePeriod,
    /// None = all time.
    pub range: Option<DateRange>,

    /// Transactions screen: rows after `filter` is applied
    pub rows: Vec<Transaction>,
    pub table: TableState,
    pub filter: Option<String>,
    pub report: Report,
    pub prev_report: Option<Report>,
    pub category_table: TableState,
    pub should_quit: bool,
}

// impl App {
//     pub fn new(state: &mut State) -> Result<Self> {
//         let today = Local::now().date_naive();
//         let period = TimePeriod::Yearly;
//         let range = Some(period.range_containing(today));
//         let rows = services::transactions(state, range)?;

//         let mut table = TableState::default();
//         if !rows.is_empty() {
//             table.select(Some(0));
//         }

//         Ok(Self {
//             today,
//             period,
//             range,
//             rows,
//             table,
//             should_quit: false,
//         })
//     }

//     pub fn set_range(&mut self, state: &mut State, range: Option<DateRange>) -> Result<()> {
//         self.range = range;
//         self.rows = services::transactions(state, range)?;
//         self.table = TableState::default();
//         if !self.rows.is_empty() {
//             self.table.select(Some(0));
//         }
//         Ok(())
//     }

//     pub fn set_period(&mut self, state: &mut State, period: TimePeriod) -> Result<()> {
//         let anchor = self.range.map_or(self.today, |r| r.start);
//         self.period = period;
//         self.set_range(state, Some(period.range_containing(anchor)))
//     }
// }

impl App {
    pub fn new(state: &mut State) -> Result<Self> {
        let today = Local::now().date_naive();
        let period = TimePeriod::Monthly;

        let mut app = Self {
            today,
            screen: Screen::Report,
            period,
            range: Some(period.range_containing(today)),
            rows: Vec::new(),
            table: TableState::default(),
            filter: None,
            report: Report::default(),
            prev_report: None,
            category_table: TableState::default(),
            should_quit: false,
        };
        app.load(state)?;
        Ok(app)
    }

    /// Reload everything derived from `range` / `filter` from the database.
    pub fn load(&mut self, state: &mut State) -> Result<()> {
        let mut rows = services::transactions(state, self.range)?;
        if let Some(category) = &self.filter {
            rows.retain(|t| &t.category == category);
        }
        self.rows = rows;
        self.table = select_first_if_any(self.rows.len());

        self.report = services::report(state, self.range)?;
        self.prev_report = match self.range {
            Some(range) => Some(services::report(state, Some(range.prev(self.period)))?),
            None => None,
        };
        self.category_table = select_first_if_any(self.report.spending_by_category.len());

        Ok(())
    }

    pub fn set_range(&mut self, state: &mut State, range: Option<DateRange>) -> Result<()> {
        self.range = range;
        self.load(state)
    }

    /// Switch granularity, anchored on the current range's start (or today for all-time).
    pub fn set_period(&mut self, state: &mut State, period: TimePeriod) -> Result<()> {
        let anchor = self.range.map_or(self.today, |r| r.start);
        self.period = period;
        self.set_range(state, Some(period.range_containing(anchor)))
    }

    /// Show only `category` on the transactions screen. `None` clears the filter.
    pub fn set_filter(&mut self, state: &mut State, category: Option<String>) -> Result<()> {
        self.filter = category;
        self.screen = Screen::Transactions;
        self.load(state)
    }

    /// The category highlighted on the report screen, if any.
    pub fn selected_category(&self) -> Option<&str> {
        self.category_table
            .selected()
            .and_then(|i| self.report.spending_by_category.get(i))
            .map(|c| c.name.as_str())
    }
}

fn select_first_if_any(len: usize) -> TableState {
    let mut table = TableState::default();
    if len > 0 {
        table.select(Some(0));
    }

    table
}
