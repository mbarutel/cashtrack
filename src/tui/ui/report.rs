use chrono::{Days, NaiveDate};
use ratatui::{
    layout::{Constraint, Layout, Rect},
    style::{Color, Style, Stylize},
    text::{Line, Span, Text},
    widgets::{Block, Cell, List, Paragraph, Row, Sparkline, Table},
    Frame,
};
use rust_decimal::Decimal;

use crate::{
    models::{
        format_decimal,
        report::{CategorySummary, LARGEST_N},
        Report,
    },
    tui::app::App,
};

const BAR_WIDTH: usize = 10;
const RIGHT_WIDTH: u16 = 30;
const SUMMARY_RIGHT_WIDTH: u16 = 34;

pub fn render(frame: &mut Frame, area: Rect, app: &mut App) {
    let [summary, middle, status] = Layout::vertical([
        Constraint::Length(5),
        Constraint::Fill(1),
        Constraint::Length(1),
    ])
    .areas(area);

    let [categories, right] =
        Layout::horizontal([Constraint::Fill(1), Constraint::Length(RIGHT_WIDTH)]).areas(middle);

    let [largest, daily] = Layout::vertical([
        Constraint::Length(LARGEST_N as u16 + 2),
        Constraint::Fill(1),
    ])
    .areas(right);

    render_summary(frame, summary, app);
    render_categories(frame, categories, app);
    render_largest(frame, largest, &app.report);
    render_daily(frame, daily, app);
    render_status(frame, status, &app.report);
}

fn render_summary(frame: &mut Frame, area: Rect, app: &App) {
    let r = &app.report;
    let prev = app.prev_report.as_ref();

    let money_line = |label: &str, value: Decimal, prev_value: Option<Decimal>, up_is_good| {
        Line::from(vec![
            Span::raw(format!(" {label:<9}{:>12} ", format_decimal(value))),
            delta(value, prev_value, up_is_good),
        ])
    };
    let left = Paragraph::new(vec![
        money_line("Income", r.income, prev.map(|p| p.income), true),
        money_line("Spending", r.spending, prev.map(|p| p.spending), false),
        money_line("Net", r.net(), prev.map(|p| p.net()), true),
    ]);

    let saved = match (r.savings_rate(), prev.and_then(|p| p.savings_rate())) {
        (Some(rate), Some(prev_rate)) => {
            format!("Saved {}% (prev {}%) ", pct(rate), pct(prev_rate))
        }
        (Some(rate), None) => format!("Saved {}% ", pct(rate)),
        (None, _) => "No income this period ".to_string(),
    };
    let mut right_lines = vec![
        Line::from(saved),
        Line::from(format!(
            "Transfer {} in / {} out ",
            format_decimal(r.transfers_in),
            format_decimal(r.transfers_out)
        )),
    ];
    if let Some(pace) = pace(app) {
        right_lines.push(Line::from(pace));
    }
    let right = Paragraph::new(right_lines).right_aligned();

    let block = Block::bordered().title(" Summary ");
    let inner = block.inner(area);
    frame.render_widget(block, area);
    let [l, rgt] =
        Layout::horizontal([Constraint::Fill(1), Constraint::Length(SUMMARY_RIGHT_WIDTH)])
            .areas(inner);
    frame.render_widget(left, l);
    frame.render_widget(right, rgt);
}

fn pct(value: Decimal) -> String {
    format!("{:.1}", value.round_dp(1))
}

fn delta(current: Decimal, previous: Option<Decimal>, up_is_good: bool) -> Span<'static> {
    let Some(previous) = previous else {
        return Span::raw("");
    };
    let diff = current - previous;
    if diff.is_zero() {
        return Span::raw("= unchanged").dim();
    };
    let (arrow, sign) = if diff > Decimal::ZERO {
        ("▲", "+")
    } else {
        ("▼", "-")
    };
    let pct = if previous.is_zero() {
        String::new()
    } else {
        format!(
            "({sign}){}%",
            pct(diff.abs() / previous.abs() * Decimal::ONE_HUNDRED)
        )
    };
    let good = (diff > Decimal::ZERO) == up_is_good;
    let color = if good { Color::Green } else { Color::Red };
    Span::styled(
        format!("{arrow} {}{pct}", format_decimal(diff.abs())),
        Style::new().fg(color),
    )
}

fn pace(app: &App) -> Option<String> {
    let range = app.range?;
    if !range.contains(app.today) {
        return None;
    }
    let elapsed = Decimal::from((app.today - range.start).num_days() + 1);
    let total = Decimal::from((range.end - range.start).num_days() + 1);
    let projected = app.report.spending / elapsed * total;
    Some(format!(
        "On pace for ~{} ",
        format_decimal(projected.round_dp(0))
    ))
}

fn render_categories(frame: &mut Frame, area: Rect, app: &mut App) {
    let r = &app.report;
    let prev = app.prev_report.as_ref();

    let right = |s: &'static str| Cell::from(Text::from(s).right_aligned());
    let header = Row::new([
        Cell::from("Category"),
        right("Total"),
        Cell::from(""),
        right("Share"),
        right("#"),
        Cell::from(""),
    ])
    .style(Style::new().bold().underlined());

    let rows = r.spending_by_category.iter().map(|c| {
        let share = r.share(c);
        Row::new([
            Cell::from(c.name.as_str()),
            Cell::from(Text::from(format_decimal(c.total)).right_aligned()),
            Cell::from(bar(share)).style(Style::new().fg(Color::Cyan)),
            Cell::from(Text::from(format!("{}%", pct(share))).right_aligned()),
            Cell::from(Text::from(c.count.to_string()).right_aligned()),
            Cell::from(trend(c, prev)),
        ])
    });

    let table = Table::new(
        rows,
        [
            Constraint::Fill(1),
            Constraint::Length(10),
            Constraint::Length(BAR_WIDTH as u16),
            Constraint::Length(6),
            Constraint::Length(3),
            Constraint::Length(1),
        ],
    )
    .header(header)
    .block(Block::bordered().title(format!(
        " Spending by category ({}) ",
        r.spending_by_category.len()
    )))
    .row_highlight_style(Style::new().reversed())
    .highlight_symbol("▶ ");

    frame.render_stateful_widget(table, area, &mut app.category_table);
}

fn bar(share_pct: Decimal) -> String {
    let halves = (share_pct / Decimal::ONE_HUNDRED * Decimal::from(BAR_WIDTH * 2))
        .round()
        .try_into()
        .unwrap_or(0usize)
        .min(BAR_WIDTH * 2);
    let mut s = "█".repeat(halves / 2);
    if halves % 2 == 1 {
        s.push('▌');
    }
    s
}

fn trend(c: &CategorySummary, prev: Option<&Report>) -> Span<'static> {
    let Some(prev) = prev else {
        return Span::raw("  ");
    };
    let before = prev
        .spending_by_category
        .iter()
        .find(|p| p.name == c.name)
        .map_or(Decimal::ZERO, |p| p.total);
    if before.is_zero() {
        return Span::raw("+").fg(Color::Yellow);
    }
    let change = (c.total - before) / before;
    let ten_pct: Decimal = "0.10".parse().unwrap();
    if change > ten_pct {
        Span::raw("▲").fg(Color::Red)
    } else if change < -ten_pct {
        Span::raw("▼").fg(Color::Green)
    } else {
        Span::raw("=").dim()
    }
}

fn render_largest(frame: &mut Frame, area: Rect, report: &Report) {
    let items = report.largest_debits.iter().map(|t| {
        Line::from(vec![
            Span::raw(format!("{:>9} ", format_decimal(t.amount.abs()))).fg(Color::Red),
            Span::raw(t.description.as_str()),
        ])
    });
    frame.render_widget(
        List::new(items).block(Block::bordered().title(" Largest ")),
        area,
    );
}

fn render_daily(frame: &mut Frame, area: Rect, app: &App) {
    let block = Block::bordered().title(" Daily Spend ");
    let inner = block.inner(area);

    let (start, end) = match app.range {
        Some(r) => (r.start, r.end),
        None => match (app.report.start_date, app.report.end_date) {
            (Some(s), Some(e)) => (s, e),
            _ => {
                frame.render_widget(block, area);
                return;
            }
        },
    };

    let daily: Vec<u64> = days(start, end)
        .map(|d| {
            app.report
                .daily_spending
                .get(&d)
                .and_then(|v| v.round().try_into().ok())
                .unwrap_or(0u64)
        })
        .collect();
    let data = bucket(&daily, inner.width as usize);

    let label = |d: NaiveDate| d.format("%d %b").to_string();
    frame.render_widget(
        Sparkline::default()
            .data(&data)
            .style(Style::new().fg(Color::Cyan))
            .block(
                block
                    .title_bottom(Line::from(label(start)).left_aligned())
                    .title_bottom(Line::from(label(end)).right_aligned()),
            ),
        area,
    );
}

fn days(start: NaiveDate, end: NaiveDate) -> impl Iterator<Item = NaiveDate> {
    let n = (end - start).num_days().max(0) as u64;
    (0..=n).map(move |i| start + Days::new(i))
}

fn bucket(values: &[u64], max_len: usize) -> Vec<u64> {
    if max_len == 0 || values.len() <= max_len {
        return values.to_vec();
    }
    let size = values.len().div_ceil(max_len);
    values.chunks(size).map(|c| c.iter().sum()).collect()
}

fn render_status(frame: &mut Frame, area: Rect, report: &Report) {
    let line = match report.uncategorised() {
        Some(c) => Line::from(format!(
            " ⚠ {} uncategorised ({}) — press u to review",
            c.count,
            format_decimal(c.total)
        ))
        .fg(Color::Yellow),
        None if report.spending.is_zero() => Line::from(" No spending in this period ").dim(),
        None => Line::from(" ✓ All spending categorised").fg(Color::Green),
    };
    frame.render_widget(line, area);
}
