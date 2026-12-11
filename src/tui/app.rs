use std::{
    collections::BTreeMap,
    ops::{Add, Range},
};

use anyhow::Result;
use chrono::{Days, NaiveDate};
use ratatui::widgets::TableState;

use crate::{
    models::{report::ReportV2, DateRange, Report, TimePeriod, Timeline, Transaction},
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

pub struct App {
    pub reference_date: NaiveDate, // to be removed
    pub screen: Screen,
    pub period: TimePeriod,       // to be removed
    pub range: Option<DateRange>, // to be removed

    /// Transactions screen: rows after `filter` is applied
    pub rows: Vec<Transaction>, // moved to timeline
    pub reports: BTreeMap<DateRange, PeriodValue>,
    pub cursor: DateRange, // moved to timeline
    pub table: TableState,
    pub filter: Option<String>,      // to be removed I think?
    pub report: Report,              // to be removed
    pub prev_report: Option<Report>, // to be removed
    pub category_table: TableState,

    pub timeline: Timeline,
    pub should_quit: bool,
}

#[derive(Debug)]
pub struct PeriodValue {
    pub report: ReportV2,
    pub transaction_range: Range<usize>,
}

impl App {
    pub fn new(state: &mut State) -> Result<Self> {
        let latest_date = state.db.last_dated_row()?.date;
        let period = TimePeriod::Monthly;

        let mut app = Self {
            reference_date: latest_date,
            screen: Screen::Report,
            period,
            // range: Some(period.range_containing(latest_date)),
            range: None,
            rows: Vec::new(),
            table: TableState::default(),
            filter: None,
            report: Report::default(),
            prev_report: None,
            category_table: TableState::default(),
            should_quit: false,

            // ---
            reports: BTreeMap::default(),
            cursor: period.range_containing(latest_date),
        };
        app.load(state)?;
        Ok(app)
    }

    /// Reload everything derived from `range` / `filter` from the database.
    pub fn load(&mut self, state: &mut State) -> Result<()> {
        // let mut rows = services::transactions(state, self.range)?;
        let mut rows = services::transactions(state, None)?;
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

        // Reports loading. This will have to go to its own implementaiton at some point
        let mut date = self.rows.last().unwrap().date;
        loop {
            let range = self.period.range_containing(date);
            if range.start >= self.reference_date {
                break;
            }

            let start_idx = self.rows.partition_point(|t| range.end < t.date);
            let end_idx = self.rows.partition_point(|t| range.start < t.date);

            self.reports.insert(
                range,
                PeriodValue {
                    report: ReportV2::new(&&self.rows[start_idx..end_idx]),
                    transaction_range: start_idx..end_idx,
                },
            );

            date = range.end.add(Days::new(1));
        }

        Ok(())
    }

    pub fn set_range(&mut self, state: &mut State, range: Option<DateRange>) -> Result<()> {
        self.range = range;
        self.load(state)
    }

    /// Switch granularity, anchored on the current range's start (or today for all-time).
    pub fn set_period(&mut self, state: &mut State, period: TimePeriod) -> Result<()> {
        let anchor = self.range.map_or(self.reference_date, |r| r.start);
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
