use anyhow::Result;
use chrono::Local;
use std::path::Path;

use crate::{
    State,
    cli::text,
    models::{Bank, DateRange, TimePeriod},
    services,
};

fn range_for(period: Option<TimePeriod>) -> Option<DateRange> {
    period.map(|p| p.range_containing(Local::now().date_naive()))
}

pub fn list(state: &mut State, period: Option<TimePeriod>) -> Result<()> {
    let range = range_for(period);
    let transactions = services::transactions(state, range)?;
    text::print_transactions(transactions);
    Ok(())
}

pub fn report(state: &mut State, period: Option<TimePeriod>) -> Result<()> {
    let range = range_for(period);
    let report = services::report(state, range)?;
    text::print_report(&report);
    Ok(())
}

pub fn recategorize(state: &mut State, period: Option<TimePeriod>) -> Result<()> {
    let transactions = services::transactions(state, range_for(period))?;
    let mut updated_transaction = Vec::new();
    let transactions_length = transactions.len();

    for mut transaction in transactions {
        let category = services::categorizer(state.config.categories(), &transaction.description);

        if transaction.category == category {
            continue;
        }

        transaction.category = category;

        updated_transaction.push(transaction);
    }

    state.db.update_transactions(&updated_transaction)?;

    println!(
        "{} rows updated out of {}",
        updated_transaction.len(),
        transactions_length
    );

    Ok(())
}

pub fn import(state: &mut State, path: &Path, bank: Bank) -> Result<()> {
    let summary = services::import(state, path, bank)?;
    text::print_import_summary(&summary);
    Ok(())
}
