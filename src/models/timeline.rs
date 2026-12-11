use std::ops::Range;

use crate::models::{report::ReportV2, DateRange, TimePeriod, Transaction};

#[derive(Default)]
pub struct Timeline {
    period: TimePeriod,
    transactions: Vec<Transaction>,
    buckets: Vec<Bucket>,
    cursor: usize,
}

#[derive(Default)]
pub struct Bucket {
    date_range: DateRange,
    report: ReportV2, // rename to Report at some point
    rows: Range<usize>,
}

impl Timeline {
    pub fn new(transactions: Vec<Transaction>, period: TimePeriod) -> Option<Self> {
        let newest = transactions.first()?.date;
        let oldest = transactions.last()?.date;

        let mut buckets = Vec::new();
        let mut date_range = period.range_containing(newest);

        loop {
            let rows = transactions.partition_point(|t| t.date > range.end)
                ..transactions.partition_point(|t| t.date >= range.start);
            let report = ReportV2::new(&transactions[rows.clone()]);
            buckets.push(Bucket {
                date_range,
                report,
                rows,
            });
            if date_range.start <= oldest {
                break;
            }
            date_range = date_range.prev(period);
        }
        buckets.reverse();

        Some(Self {
            period,
            transactions,
            buckets,
            cursor: buckets.len() - 1,
        })
    }

    pub fn current(&self) -> &Bucket {
        &self.buckets[self.cursor]
    }

    pub fn previous(&self) -> Option<&Bucket> {
        self.cursor.checked_sub(1).map(|i| &self.buckets[i])
    }

    pub fn transactions(&self) -> &[Transaction] {
        todo!()
    }

    pub fn back(&mut self) {
        todo!()
    }

    pub fn forward(&mut self) {
        todo!()
    }

    pub fn trailing(&self, n: usize) -> &[Bucket] {
        todo!()
    }
}
