use std::borrow::Cow;

use super::{LayoutData, ValidatedLayoutData};

pub static A: ValidatedLayoutData = ValidatedLayoutData::validate(&LayoutData {
    envelope: Cow::Borrowed(&[1, 6, 8, 7, 5, 4, 3]),
    boundaries: (
        Cow::Borrowed(&[2, 4]),
        Cow::Borrowed(&[3]),
        Cow::Borrowed(&[1, 2, 4]),
    ),
    internal_adjacencies: Cow::Borrowed(&[
        (1, 2),
        (1, 4),
        (1, 5),
        (1, 6),
        (2, 3),
        (2, 4),
        (3, 4),
        (4, 5),
        (5, 6),
        (5, 7),
        (5, 8),
        (6, 8),
        (7, 8),
    ]),
    terrains: Cow::Borrowed(&['M', 'W', 'J', 'S', 'W', 'M', 'S', 'J']),
    coastals: Cow::Borrowed(&[1, 2, 3]),
})
.unwrap();
pub static B: ValidatedLayoutData = ValidatedLayoutData::validate(&LayoutData {
    envelope: Cow::Borrowed(&[1, 6, 8, 7, 4, 3]),
    boundaries: (
        Cow::Borrowed(&[1, 4]),
        Cow::Borrowed(&[3]),
        Cow::Borrowed(&[1, 3]),
    ),
    internal_adjacencies: Cow::Borrowed(&[
        (1, 2),
        (1, 4),
        (1, 5),
        (1, 6),
        (2, 3),
        (2, 4),
        (3, 4),
        (4, 5),
        (4, 7),
        (5, 6),
        (5, 7),
        (6, 7),
        (6, 8),
        (7, 8),
    ]),
    terrains: Cow::Borrowed(&['W', 'M', 'S', 'J', 'S', 'W', 'M', 'J']),
    coastals: Cow::Borrowed(&[1, 2, 3]),
})
.unwrap();
pub static C: ValidatedLayoutData = ValidatedLayoutData::validate(&LayoutData {
    envelope: Cow::Borrowed(&[1, 6, 8, 7, 4, 3]),
    boundaries: (
        Cow::Borrowed(&[2, 4]),
        Cow::Borrowed(&[4, 6]),
        Cow::Borrowed(&[4]),
    ),
    internal_adjacencies: Cow::Borrowed(&[
        (1, 2),
        (1, 5),
        (1, 6),
        (2, 3),
        (2, 4),
        (2, 5),
        (3, 4),
        (4, 5),
        (4, 7),
        (5, 6),
        (5, 7),
        (6, 7),
        (6, 8),
        (7, 8),
    ]),
    terrains: Cow::Borrowed(&['J', 'S', 'M', 'J', 'W', 'S', 'M', 'W']),
    coastals: Cow::Borrowed(&[1, 2, 3]),
})
.unwrap();
pub static D: ValidatedLayoutData = ValidatedLayoutData::validate(&LayoutData {
    envelope: Cow::Borrowed(&[1, 8, 7, 6, 4, 3]),
    boundaries: (
        Cow::Borrowed(&[6]),
        Cow::Borrowed(&[3, 6]),
        Cow::Borrowed(&[2, 5]),
    ),
    internal_adjacencies: Cow::Borrowed(&[
        (1, 2),
        (1, 5),
        (1, 7),
        (1, 8),
        (2, 3),
        (2, 4),
        (2, 5),
        (3, 4),
        (4, 5),
        (4, 6),
        (5, 6),
        (5, 7),
        (6, 7),
        (7, 8),
    ]),
    terrains: Cow::Borrowed(&['W', 'J', 'W', 'S', 'M', 'J', 'S', 'M']),
    coastals: Cow::Borrowed(&[1, 2, 3]),
})
.unwrap();
pub static E: ValidatedLayoutData = ValidatedLayoutData::validate(&LayoutData {
    envelope: Cow::Borrowed(&[1, 7, 8, 6, 4, 3]),
    boundaries: (
        Cow::Borrowed(&[3, 5]),
        Cow::Borrowed(&[5]),
        Cow::Borrowed(&[1, 4]),
    ),
    internal_adjacencies: Cow::Borrowed(&[
        (1, 2),
        (1, 5),
        (1, 7),
        (2, 3),
        (2, 5),
        (3, 4),
        (3, 5),
        (4, 5),
        (4, 6),
        (4, 7),
        (5, 7),
        (6, 7),
        (6, 8),
        (7, 8),
    ]),
    terrains: Cow::Borrowed(&['S', 'M', 'J', 'W', 'M', 'S', 'J', 'W']),
    coastals: Cow::Borrowed(&[1, 2, 3]),
})
.unwrap();
pub static F: ValidatedLayoutData = ValidatedLayoutData::validate(&LayoutData {
    envelope: Cow::Borrowed(&[1, 6, 8, 7, 4, 3]),
    boundaries: (
        Cow::Borrowed(&[3, 6]),
        Cow::Borrowed(&[4]),
        Cow::Borrowed(&[2, 5]),
    ),
    internal_adjacencies: Cow::Borrowed(&[
        (1, 2),
        (1, 5),
        (1, 6),
        (2, 3),
        (2, 4),
        (2, 5),
        (3, 4),
        (4, 5),
        (4, 7),
        (4, 8),
        (5, 6),
        (5, 8),
        (6, 8),
        (7, 8),
    ]),
    terrains: Cow::Borrowed(&['S', 'J', 'W', 'M', 'J', 'M', 'W', 'S']),
    coastals: Cow::Borrowed(&[1, 2, 3]),
})
.unwrap();
pub static G: ValidatedLayoutData = ValidatedLayoutData::validate(&LayoutData {
    envelope: Cow::Borrowed(&[1, 6, 8, 7, 4, 3]),
    boundaries: (
        Cow::Borrowed(&[3, 5]),
        Cow::Borrowed(&[4]),
        Cow::Borrowed(&[1, 3]),
    ),
    internal_adjacencies: Cow::Borrowed(&[
        (1, 2),
        (1, 6),
        (2, 3),
        (2, 4),
        (2, 5),
        (2, 6),
        (3, 4),
        (4, 5),
        (4, 7),
        (5, 6),
        (5, 7),
        (5, 8),
        (6, 8),
        (7, 8),
    ]),
    terrains: Cow::Borrowed(&['M', 'W', 'S', 'W', 'S', 'J', 'J', 'M']),
    coastals: Cow::Borrowed(&[1, 2, 3]),
})
.unwrap();
pub static H: ValidatedLayoutData = ValidatedLayoutData::validate(&LayoutData {
    envelope: Cow::Borrowed(&[1, 8, 7, 4, 3]),
    boundaries: (
        Cow::Borrowed(&[4]),
        Cow::Borrowed(&[2, 6]),
        Cow::Borrowed(&[4]),
    ),
    internal_adjacencies: Cow::Borrowed(&[
        (1, 2),
        (1, 6),
        (1, 8),
        (2, 3),
        (2, 5),
        (2, 6),
        (3, 4),
        (3, 5),
        (4, 5),
        (4, 7),
        (5, 6),
        (5, 7),
        (6, 7),
        (6, 8),
        (7, 8),
    ]),
    terrains: Cow::Borrowed(&['J', 'S', 'M', 'M', 'J', 'W', 'W', 'S']),
    coastals: Cow::Borrowed(&[1, 2, 3]),
})
.unwrap();
