// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

//! The seats of a [`TicketBooking`](super::TicketBooking): which ones a click takes together, and how they are
//! written.

use gpui::SharedString;

use super::{TicketSeat, TicketSeatStatus};

/// The seats of a hall as they are drawn: the rows from the front to the back, the columns, and the aisles between
/// them.
#[derive(Clone, Debug)]
pub(super) struct Hall {
    pub(super) seats: Vec<TicketSeat>,
    pub(super) rows: Vec<SharedString>,
    pub(super) columns: usize,
    /// The columns an aisle comes after, in order.
    pub(super) aisles: Vec<usize>,
}

impl Hall {
    /// `rows` of `columns` seats each, with the seats named in `taken` taken.
    pub(super) fn generate(
        rows: &[SharedString],
        columns: usize,
        taken: &[SharedString],
        price: f64,
        aisles: &[usize],
    ) -> Self {
        let columns = columns.max(1);
        let seats = rows
            .iter()
            .flat_map(|row| (1..=columns).map(move |number| TicketSeat::new(row.clone(), number).price(price)))
            .map(|seat| if taken.contains(&seat.id) { seat.taken() } else { seat })
            .collect();
        Self {
            seats,
            rows: rows.to_vec(),
            columns,
            aisles: sorted_aisles(aisles, columns),
        }
    }

    /// The hall of `seats`: its rows are in the order of `rows`, and those `rows` does not name come after them in the
    /// order of the seats.
    pub(super) fn of(seats: Vec<TicketSeat>, rows: &[SharedString], aisles: &[usize]) -> Self {
        let mut seen: Vec<SharedString> = Vec::new();
        for seat in &seats {
            if !seen.contains(&seat.row) {
                seen.push(seat.row.clone());
            }
        }
        let columns = seats.iter().map(|seat| seat.number).max().unwrap_or(1).max(1);
        let known = rows.iter().filter(|row| seen.contains(row));
        let unknown = seen.iter().filter(|row| !rows.contains(row));
        Self {
            rows: known.chain(unknown).cloned().collect(),
            columns,
            aisles: sorted_aisles(aisles, columns),
            seats,
        }
    }

    /// The seat named `id`.
    pub(super) fn position(&self, id: &str) -> Option<usize> {
        self.seats.iter().position(|seat| seat.id == id)
    }

    pub(super) fn is_free(&self, seat: usize) -> bool {
        self.seats[seat].status != TicketSeatStatus::Taken
    }

    /// How many aisles are before `column`.
    pub(super) fn aisles_before(&self, column: usize) -> usize {
        self.aisles.iter().filter(|&&aisle| column > aisle).count()
    }

    fn row_index(&self, row: &str) -> Option<usize> {
        self.rows.iter().position(|name| name == row)
    }

    /// EasyUI's `resolveGroupForAnchor`: the `count` seats a click on `anchor` takes. They are next to each other
    /// on its side of the aisle if there is room, or else across the aisle, or else the nearest free ones of its row
    /// and then of the rows around it.
    pub(super) fn group(&self, anchor: usize, count: usize) -> Vec<usize> {
        if !self.is_free(anchor) || count == 0 {
            return Vec::new();
        }
        if count == 1 {
            return vec![anchor];
        }
        let TicketSeat { row, number, .. } = &self.seats[anchor];
        let number = *number;
        let mut in_row: Vec<usize> = (0..self.seats.len())
            .filter(|&seat| self.seats[seat].row == *row)
            .collect();
        in_row.sort_by_key(|&seat| self.seats[seat].number);

        let block = self.aisles_before(number);
        let same_block: Vec<usize> = in_row
            .iter()
            .copied()
            .filter(|&seat| self.aisles_before(self.seats[seat].number) == block)
            .collect();
        if let Some(run) = self
            .best_run(&same_block, number, count)
            .or_else(|| self.best_run(&in_row, number, count))
        {
            return run;
        }

        let mut free: Vec<usize> = in_row.into_iter().filter(|&seat| self.is_free(seat)).collect();
        free.sort_by_key(|&seat| self.seats[seat].number.abs_diff(number));
        if free.len() >= count {
            free.truncate(count);
            free.sort_by_key(|&seat| self.seats[seat].number);
            return free;
        }
        let from = self.row_index(row).unwrap_or(0);
        let mut others: Vec<usize> = (0..self.seats.len())
            .filter(|&seat| self.seats[seat].row != *row && self.is_free(seat))
            .collect();
        others.sort_by_key(|&seat| {
            let seat = &self.seats[seat];
            (
                self.row_index(&seat.row).unwrap_or(0).abs_diff(from),
                seat.number.abs_diff(number),
            )
        });
        let left = count - free.len();
        free.extend(others.into_iter().take(left));
        free
    }

    /// EasyUI's `findBestContiguousRun`: among `seats` (in order), the `count` free ones next to each other that start
    /// at `anchor`, or that hold it, or that are nearest to it.
    fn best_run(&self, seats: &[usize], anchor: usize, count: usize) -> Option<Vec<usize>> {
        let number = |seat: &usize| self.seats[*seat].number;
        seats
            .windows(count)
            .filter(|run| {
                run.iter().all(|&seat| self.is_free(seat))
                    && run.windows(2).all(|pair| number(&pair[1]) == number(&pair[0]) + 1)
            })
            .min_by_key(|run| {
                let (first, last) = (number(&run[0]), number(&run[count - 1]));
                // Twice the distance of the anchor from the run's middle, to stay whole.
                let distance = (first + last).abs_diff(2 * anchor);
                if first == anchor {
                    0
                } else if (first..=last).contains(&anchor) {
                    20 + distance
                } else {
                    200 + distance
                }
            })
            .map(<[usize]>::to_vec)
    }

    /// The numbers of `seats` in each of their rows, from the front to the back.
    fn by_row(&self, seats: &[usize]) -> Vec<(SharedString, Vec<usize>)> {
        let mut rows: Vec<(SharedString, Vec<usize>)> = Vec::new();
        for &seat in seats {
            let TicketSeat { row, number, .. } = &self.seats[seat];
            match rows.iter_mut().find(|(name, _)| name == row) {
                Some((_, numbers)) => numbers.push(*number),
                None => rows.push((row.clone(), vec![*number])),
            }
        }
        rows.sort_by_key(|(row, _)| self.row_index(row));
        rows
    }

    /// `seats` in the summary under the hall: "Row D" and "· Seats 4–6".
    pub(super) fn summary(&self, seats: &[usize]) -> Summary {
        let rows = self.by_row(seats);
        match rows.as_slice() {
            [] => Summary {
                primary: "No seats selected".into(),
                secondary: String::new(),
                flat: "No seats".into(),
            },
            [(row, numbers)] => {
                let label = if numbers.len() == 1 { "Seat" } else { "Seats" };
                let secondary = format!("· {label} {}", numbers_label(numbers));
                Summary {
                    primary: format!("Row {row}"),
                    flat: format!("Row {row} {secondary}"),
                    secondary,
                }
            }
            rows => {
                let flat = labels(rows).join(", ");
                Summary {
                    primary: format!("{} seats", seats.len()),
                    secondary: format!("· {flat}"),
                    flat,
                }
            }
        }
    }

    /// `seats` in the pill over them: "Row D · 4–6".
    pub(super) fn tooltip(&self, seats: &[usize]) -> String {
        match self.by_row(seats).as_slice() {
            [] => String::new(),
            [(row, numbers)] => format!("Row {row} · {}", numbers_label(numbers)),
            rows => labels(rows).join(" · "),
        }
    }
}

/// How the seats chosen are written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Summary {
    pub(super) primary: String,
    pub(super) secondary: String,
    pub(super) flat: String,
}

fn labels(rows: &[(SharedString, Vec<usize>)]) -> Vec<String> {
    rows.iter()
        .map(|(row, numbers)| format!("{row}{}", numbers_label(numbers)))
        .collect()
}

/// "4–6" for numbers in a row, and "4, 6" for others.
fn numbers_label(numbers: &[usize]) -> String {
    let mut sorted = numbers.to_vec();
    sorted.sort_unstable();
    match sorted.as_slice() {
        [first, .., last] if sorted.windows(2).all(|pair| pair[1] == pair[0] + 1) => format!("{first}–{last}"),
        numbers => numbers.iter().map(usize::to_string).collect::<Vec<_>>().join(", "),
    }
}

/// The aisles inside `columns`, in order and each once.
fn sorted_aisles(aisles: &[usize], columns: usize) -> Vec<usize> {
    let mut aisles: Vec<usize> = aisles
        .iter()
        .copied()
        .filter(|aisle| (1..columns).contains(aisle))
        .collect();
    aisles.sort_unstable();
    aisles.dedup();
    aisles
}

/// The number of a booking's reference, `TKT-{number}`, made from the names of its seats.
pub(super) fn reference(seats: &[TicketSeat]) -> u32 {
    let hash = seats
        .iter()
        .flat_map(|seat| seat.id.encode_utf16())
        .fold(100, |hash, unit| (hash * 31 + u32::from(unit)) % 900);
    100 + hash
}

#[cfg(test)]
mod tests {
    use super::super::{DEFAULT_ROWS, DEFAULT_TAKEN};
    use super::*;

    fn hall() -> Hall {
        Hall::generate(
            &DEFAULT_ROWS.map(SharedString::from),
            12,
            &DEFAULT_TAKEN.map(SharedString::from),
            12.,
            &[6],
        )
    }

    fn names(hall: &Hall, seats: &[usize]) -> String {
        let names: Vec<&str> = seats.iter().map(|&seat| hall.seats[seat].id.as_ref()).collect();
        names.join(" ")
    }

    // Each group as EasyUI's `resolveGroupForAnchor` gives it for the same hall.
    #[test]
    fn a_click_takes_the_seats_easyui_takes() {
        let hall = hall();
        for (anchor, count, seats, tooltip) in [
            ("C8", 3, "C8 C9 C10", "Row C · 8–10"),
            ("C6", 3, "C6 C7 C8", "Row C · 6–8"),
            ("C12", 3, "C10 C11 C12", "Row C · 10–12"),
            ("A6", 2, "A5 A6", "Row A · 5–6"),
            ("D3", 4, "D3 D4 D5 D6", "Row D · 3–6"),
            ("E9", 5, "E5 E6 E8 E9 E10", "Row E · 5, 6, 8, 9, 10"),
            ("F4", 8, "F4 F5 F6 F7 F8 F9 F10 F11", "Row F · 4–11"),
            ("H1", 2, "H4 H5", "Row H · 4–5"),
            ("D10", 4, "D3 D4 D5 D6", "Row D · 3–6"),
            ("B1", 3, "", ""),
            ("G6", 1, "G6", "Row G · 6"),
        ] {
            let group = hall.group(hall.position(anchor).unwrap(), count);
            assert_eq!(names(&hall, &group), seats, "{count} from {anchor}");
            assert_eq!(hall.tooltip(&group), tooltip, "{count} from {anchor}");
        }
    }

    #[test]
    fn a_group_too_large_for_its_row_goes_on_in_the_next() {
        let rows = ["A", "B", "C"].map(SharedString::from);
        let hall = Hall::generate(&rows, 4, &["A2", "A3", "B3"].map(SharedString::from), 1., &[2]);
        let group = hall.group(hall.position("A4").unwrap(), 6);
        assert_eq!(names(&hall, &group), "A4 A1 B4 B2 B1 C4");
        assert_eq!(hall.tooltip(&group), "A1, 4 · B1, 2, 4 · C4");
        assert_eq!(hall.summary(&group).primary, "6 seats");
        assert_eq!(hall.summary(&group).flat, "A1, 4, B1, 2, 4, C4");
    }

    #[test]
    fn a_booking_has_the_reference_easyui_gives_it() {
        let hall = hall();
        let booked = |ids: [&str; 3]| ids.map(|id| hall.seats[hall.position(id).unwrap()].clone());
        assert_eq!(reference(&booked(["D4", "D5", "D6"])), 443);
        assert_eq!(reference(&booked(["C8", "C9", "C10"])), 431);
    }
}
