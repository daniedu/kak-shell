use std::time::Duration;

use crate::theme;
use amane::{Center, Column, Parent, Rectangle, Row, Service, Text, Weight, Widget, children};

struct LocalTime {
    clock: String,
}

struct CalendarDate {
    year: i32,
    month: u32,
    day: u32,
    weekday: String,
    month_name: String,
    first_weekday: usize,
}

impl Service for LocalTime {
    fn new() -> Self {
        Self::read_time()
    }

    fn interval() -> Duration {
        Duration::from_secs(1)
    }

    fn update(&mut self) -> bool {
        let next = Self::read_time();
        if self.clock == next.clock {
            false
        } else {
            *self = next;
            true
        }
    }
}

impl Service for CalendarDate {
    fn new() -> Self {
        Self::read_date()
    }

    fn interval() -> Duration {
        Duration::from_secs(3600)
    }

    fn update(&mut self) -> bool {
        let next = Self::read_date();
        if self.year == next.year && self.month == next.month && self.day == next.day {
            false
        } else {
            *self = next;
            true
        }
    }
}

impl LocalTime {
    fn read_time() -> Self {
        Self {
            clock: amane::output("date '+%I:%M %p'").trim().to_string(),
        }
    }
}

impl CalendarDate {
    fn read_date() -> CalendarDate {
        let raw = amane::output("date '+%Y %m %d %A %B'");
        let mut fields = raw.split_whitespace();
        let year = fields.next().unwrap_or("0").parse().unwrap_or(0);
        let month = fields.next().unwrap_or("1").parse().unwrap_or(1);
        let day = fields.next().unwrap_or("1").parse().unwrap_or(1);
        let weekday = fields.next().unwrap_or_default().to_string();
        let month_name = fields.next().unwrap_or_default().to_string();
        let first_weekday = amane::output(&format!("date -d '{year}-{month:02}-01' +%u"))
            .trim()
            .parse::<usize>()
            .unwrap_or(1)
            .saturating_sub(1);
        CalendarDate {
            year,
            month,
            day,
            weekday,
            month_name,
            first_weekday,
        }
    }
}

pub fn time_view() -> impl Widget {
    let time = LocalTime::read();
    Rectangle::new()
        .width(Parent)
        .height(Parent)
        .fill(theme::get().bg)
        .align_child(Center, Center)
        .child(Column::new(children![
            Text::new(&time.clock)
                .size(40.0)
                .weight(Weight::Bold)
                .color(theme::get().text),
        ]))
}

pub fn date_view() -> impl Widget {
    let date = CalendarDate::read();
    let mut cells = Vec::<Box<dyn Widget>>::new();
    for label in ["Mo", "Tu", "We", "Th", "Fr", "Sa", "Su"] {
        cells.push(Box::new(calendar_cell(label.to_string(), false, true)));
    }

    let mut days = vec![0_u32; date.first_weekday];
    days.extend(1..=days_in_month(date.year, date.month));
    days.resize(42, 0);
    let mut weeks = Vec::<Box<dyn Widget>>::new();
    for week in days.chunks(7) {
        let row: Vec<Box<dyn Widget>> = week
            .iter()
            .map(|day| {
                let current = *day == date.day;
                let label = if *day == 0 {
                    String::new()
                } else {
                    day.to_string()
                };
                Box::new(calendar_cell(label, current, false)) as Box<dyn Widget>
            })
            .collect();
        weeks.push(Box::new(Row::new(row)));
    }
    let mut calendar_rows = vec![Box::new(Row::new(cells)) as Box<dyn Widget>];
    calendar_rows.extend(weeks);

    Rectangle::new()
        .width(Parent)
        .height(Parent)
        .fill(theme::get().bg)
        .padding(8.0)
        .align_child(Center, Center)
        .child(
            Column::new(children![
                Text::new(format!("{} {}", date.month_name, date.year))
                    .size(18.0)
                    .weight(Weight::Bold)
                    .color(theme::get().text),
                Text::new(format!("{}  {}", date.weekday, date.day))
                    .size(12.0)
                    .color(theme::get().text_muted),
                Column::new(calendar_rows).gap(2.0),
            ])
            .gap(4.0),
        )
}

fn calendar_cell(label: String, current: bool, muted: bool) -> impl Widget {
    let mut text = Text::new(label).size(11.0).color(if muted || !current {
        theme::get().text_muted
    } else {
        theme::get().text
    });
    if current {
        text = text.weight(Weight::Bold);
    }
    Rectangle::new()
        .width(30.0)
        .height(20.0)
        .align_child(Center, Center)
        .child(text)
}

fn days_in_month(year: i32, month: u32) -> u32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) => 29,
        2 => 28,
        _ => 30,
    }
}
