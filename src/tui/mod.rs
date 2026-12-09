mod app;
mod ui;

use anyhow::Result;
use ratatui::crossterm::{
    cursor,
    event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers},
};

use crate::{
    models::{TimePeriod, UNCATEGORISED},
    tui::app::{App, Screen},
    State,
};

pub fn run(state: &mut State) -> Result<()> {
    let mut app = App::new(state)?;

    ratatui::run(|terminal| {
        while !app.should_quit {
            terminal.draw(|frame| ui::render(frame, &mut app))?;
            handle_event(&mut app, state)?;
        }

        Ok(())
    })
}

fn handle_event(app: &mut App, state: &mut State) -> Result<()> {
    if let Event::Key(key) = event::read()? {
        if key.kind != KeyEventKind::Press {
            return Ok(());
        }
        if !handle_global_key(app, state, key)? {
            match app.screen {
                Screen::Transactions => handle_transactions_key(app, state, key)?,
                Screen::Report => handle_report_key(app, state, key)?,
            }
        }
    }
    Ok(())
}

/// Keys that work on every screen. Returns `true` if the key was consumed.
fn handle_global_key(app: &mut App, state: &mut State, key: KeyEvent) -> Result<bool> {
    match (key.code, key.modifiers) {
        (KeyCode::Char('q'), _) | (KeyCode::Char('c'), KeyModifiers::CONTROL) => {
            app.should_quit = true;
        }
        (KeyCode::Tab, _) => app.screen = app.screen.next(),
        (KeyCode::Left, _) => {
            // if let Some(range) = app.range {
            //     let prev_range = range.prev(app.period);

            //     app.set_range(state, Some(prev_range))?;

            // }
            app.cursor = app.cursor.prev(app.period);
        }
        (KeyCode::Right, _) => {
            // if let Some(range) = app.range {
            //     let next_range = range.next(app.period);

            //     if next_range.start > app.reference_date {
            //         return Ok(true);
            //     }

            //     app.set_range(state, Some(next_range))?;
            // }
            app.cursor = app.cursor.next(app.period);
        }
        (KeyCode::Char('a'), _) => app.set_range(state, None)?,
        (KeyCode::Char('w'), _) => app.set_period(state, TimePeriod::Weekly)?,
        (KeyCode::Char('f'), _) => app.set_period(state, TimePeriod::Fortnightly)?,
        (KeyCode::Char('m'), _) => app.set_period(state, TimePeriod::Monthly)?,
        (KeyCode::Char('y'), _) => app.set_period(state, TimePeriod::Yearly)?,
        (KeyCode::Char('u'), _) => app.set_filter(state, Some(UNCATEGORISED.to_string()))?,
        _ => return Ok(false),
    }

    Ok(true)
}

fn handle_transactions_key(app: &mut App, state: &mut State, key: KeyEvent) -> Result<()> {
    const PAGE: u16 = 10;
    match (key.code, key.modifiers) {
        (KeyCode::Esc, _) if app.filter.is_some() => app.set_filter(state, None)?,
        (KeyCode::Esc, _) => app.should_quit = true,
        (KeyCode::Down, KeyModifiers::ALT) => app.table.scroll_down_by(PAGE),
        (KeyCode::Up, KeyModifiers::ALT) => app.table.scroll_up_by(PAGE),
        (KeyCode::Down | KeyCode::Char('j'), _) => app.table.select_next(),
        (KeyCode::Up | KeyCode::Char('k'), _) => app.table.select_previous(),
        (KeyCode::Home | KeyCode::Char('g'), _) => app.table.select_first(),
        (KeyCode::End | KeyCode::Char('G'), _) => app.table.select_last(),
        _ => {}
    }

    Ok(())
}

fn handle_report_key(app: &mut App, state: &mut State, key: KeyEvent) -> Result<()> {
    match key.code {
        KeyCode::Esc => app.should_quit = true,
        KeyCode::Down | KeyCode::Char('j') => app.category_table.select_next(),
        KeyCode::Up | KeyCode::Char('k') => app.category_table.select_previous(),
        KeyCode::Home | KeyCode::Char('g') => app.category_table.select_first(),
        KeyCode::End | KeyCode::Char('G') => app.category_table.select_last(),
        KeyCode::Enter => {
            if let Some(category) = app.selected_category().map(str::to_string) {
                app.set_filter(state, Some(category))?;
            }
        }
        _ => {}
    }

    Ok(())
}
