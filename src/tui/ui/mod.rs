mod report;
mod transactions;

use ratatui::{
    layout::{Constraint, Layout},
    style::{Style, Stylize},
    symbols,
    text::Line,
    widgets::Tabs,
    Frame,
};

use super::app::{App, Screen};

pub fn render(frame: &mut Frame, app: &mut App) {
    let [header, body, footer] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Fill(1),
        Constraint::Length(1),
    ])
    .areas(frame.area());

    render_header(frame, header, app);

    match app.screen {
        Screen::Transactions => transactions::render(frame, body, app),
        Screen::Report => report::render(frame, body, app),
    }

    let keys = match app.screen {
        Screen::Transactions => {
            " j/k move  ←/→ period  w/f/m/y/a range  u unknown  Tab report  q quit"
        }
        Screen::Report => {
            " j/k move  Enter drill in  ←/→ period  w/f/m/y/a range  Tab transactions  q quit"
        }
    };
    frame.render_widget(Line::from(keys).style(Style::new().dim()), footer);
}

fn render_header(frame: &mut Frame, area: ratatui::layout::Rect, app: &App) {
    // let range = match app.range {
    //     Some(range) => format!("{} · {range}", app.period),
    //     None => "All time".to_string(),
    // };
    let range = format!("{} . {}", app.period, app.cursor);

    let tabs_width = Screen::ALL
        .iter()
        .map(|s| s.title().len() as u16 + 3)
        .sum::<u16>();
    let [title, tabs] =
        Layout::horizontal([Constraint::Fill(1), Constraint::Length(tabs_width)]).areas(area);

    frame.render_widget(
        Line::from(vec![
            " cashtrack ".bold().reversed(),
            format!("  {range}").into(),
        ]),
        title,
    );

    let selected = Screen::ALL
        .iter()
        .position(|s| *s == app.screen)
        .unwrap_or(0);
    frame.render_widget(
        Tabs::new(Screen::ALL.iter().map(|s| s.title()))
            .select(selected)
            .highlight_style(Style::new().underlined())
            .divider(symbols::DOT),
        tabs,
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{DateRange, Report, TimePeriod, Transaction};
    use chrono::NaiveDate;
    use ratatui::{backend::TestBackend, widgets::TableState, Terminal};
    use std::collections::{BTreeMap, HashSet};

    fn d(day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 8, day).unwrap()
    }

    fn tx(id: i64, day: u32, amount: &str, cat: &str, desc: &str) -> Transaction {
        Transaction {
            id,
            date: d(day),
            amount: amount.parse().unwrap(),
            category: cat.into(),
            description: desc.into(),
            bank: "Commonwealth".into(),
        }
    }

    fn transfers() -> HashSet<String> {
        ["Anastasia In".to_string()].into_iter().collect()
    }

    fn app(screen: Screen) -> App {
        let rows = vec![
            tx(1, 4, "-17.50", "Groceries", "WOOLWORTHS 2764 NERANG"),
            tx(2, 1, "1000.00", "Anastasia In", "Transfer from xx9058"),
            tx(3, 2, "-645.00", "Rent", "Transfer To Castle Property"),
            tx(4, 3, "-30.00", "Unknown", "SQ *SOMETHING"),
            tx(5, 3, "2000.00", "Salary", "PAYROLL"),
        ];
        let prev = vec![tx(9, 1, "-600.00", "Rent", "Transfer To Castle Property")];
        App {
            reference_date: d(5),
            screen,
            period: TimePeriod::Monthly,
            range: Some(TimePeriod::Monthly.range_containing(d(5))),
            report: Report::new(&rows, &transfers()),
            prev_report: Some(Report::new(&prev, &transfers())),
            rows,
            table: TableState::default().with_selected(0),
            filter: None,
            category_table: TableState::default().with_selected(0),
            reports: BTreeMap::default(),
            should_quit: false,
        }
    }

    fn draw(app: &mut App, width: u16, height: u16) -> String {
        let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
        terminal.draw(|f| render(f, app)).unwrap();
        terminal.backend().to_string()
    }

    #[test]
    fn renders_transactions_table() {
        let out = draw(&mut app(Screen::Transactions), 80, 10);

        assert!(out.contains("Monthly · 01 Aug 2026 - 31 Aug 2026"));
        assert!(out.contains("▶ 2026-08-04"));
        assert!(out.contains("-17.50"));
        assert!(out.contains("Transactions (5)"));
    }

    #[test]
    fn renders_report_screen() {
        let out = draw(&mut app(Screen::Report), 100, 24);

        // summary: transfers excluded, delta against previous month, pace shown (today is in range)
        assert!(out.contains("Income       2,000.00"));
        assert!(out.contains("Spending       692.50"));
        assert!(out.contains("▲ 92.50 (+15.4%)"));
        assert!(out.contains("Transfers 1,000.00 in / 0.00 out"));
        assert!(out.contains("On pace for ~4,294.00"));
        assert!(out.contains("Saved 65.4%"));
        // categories ranked, rent up >10% vs prev, unknown flagged
        assert!(out.contains("▶ Rent"));
        assert!(out.contains("93.1%"));
        assert!(out.contains("1 uncategorised (30.00)"));
        assert!(out.contains("645.00 Transfer To Castle"));
    }
}
