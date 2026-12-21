use std::{
    borrow::Cow,
    collections::{BTreeMap, BTreeSet, HashMap},
    iter::Peekable,
    rc::Rc,
    sync::LazyLock,
};

use either::Either;
use enum_map::{Enum, EnumMap, enum_map};

pub mod data;

type LayoutDataBoundary = Cow<'static, [usize]>;

#[derive(Hash, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct LayoutData {
    pub envelope: Cow<'static, [usize]>,
    pub boundaries: (LayoutDataBoundary, LayoutDataBoundary, LayoutDataBoundary),
    pub internal_adjacencies: Cow<'static, [(usize, usize)]>,
    pub terrains: Cow<'static, [char]>,
    pub coastals: Cow<'static, [usize]>,
    pub setup_symbols: Cow<'static, [Cow<'static, [Cow<'static, str>]>]>,
}

#[derive(Hash, PartialEq, Eq)]
pub struct ValidatedLayoutData<'a>(&'a LayoutData);

impl<'a> ValidatedLayoutData<'a> {
    pub const fn validate(data: &'a LayoutData) -> Option<Self> {
        const fn validate_terrains(terrains: &[char]) -> bool {
            let len = terrains.len();
            let mut i = 0;
            while i < len {
                if Terrain::from_char(terrains[i]).is_none() {
                    return false;
                }
                i += 1;
            }
            true
        }

        const fn validate_land(land: usize, num_lands: usize) -> bool {
            land > 0 && land <= num_lands
        }

        const fn validate_envelope(
            envelope: &[usize],
            boundaries: &(&[usize], &[usize], &[usize]),
            num_lands: usize,
        ) -> bool {
            let len = envelope.len();
            let mut i = 0;
            while i < len {
                if !validate_land(envelope[i], num_lands) {
                    return false;
                }
                i += 1;
            }
            len == boundaries.0.len() + boundaries.1.len() + boundaries.2.len() + 1
        }

        const fn validate_boundaries(boundaries: &[usize]) -> bool {
            let len = boundaries.len();
            let mut i = 0;
            while i < len {
                if boundaries[i] < Boundary::MIN.0 || boundaries[i] > Boundary::MAX.0 {
                    return false;
                }
                i += 1;
            }
            true
        }

        const fn validate_internal_adjacencies(
            adjacencies: &[(usize, usize)],
            num_lands: usize,
        ) -> bool {
            let len = adjacencies.len();
            let mut i = 0;
            while i < len {
                let (land0, land1) = adjacencies[i];
                if land0 == land1
                    || !validate_land(land0, num_lands)
                    || !validate_land(land1, num_lands)
                {
                    return false;
                }
                i += 1;
            }
            true
        }

        const fn validate_coastals(coastals: &[usize], num_lands: usize) -> bool {
            let len = coastals.len();
            let mut i = 0;
            while i < len {
                if !validate_land(coastals[i], num_lands) {
                    return false;
                }
                i += 1;
            }
            true
        }

        const fn as_slice<'a, T>(cow: &'a Cow<'a, [T]>) -> &'a [T]
        where
            [T]: ToOwned<Owned = Vec<T>>,
        {
            match cow {
                Cow::Borrowed(b) => b,
                Cow::Owned(o) => o.as_slice(),
            }
        }

        const fn validate_setup_symbols(
            setup: &[Cow<'_, [Cow<'_, str>]>],
            num_lands: usize,
        ) -> bool {
            let len = setup.len();
            if len != num_lands {
                return false;
            }
            let mut i = 0;
            while i < len {
                let slice = as_slice(&setup[i]);
                let ilen = slice.len();
                let mut j = 0;
                while j < ilen {
                    let s = match &slice[j] {
                        Cow::Borrowed(b) => b,
                        Cow::Owned(o) => o.as_str(),
                    };
                    if SetupSymbol::from_str(s).is_none() {
                        return false;
                    }
                    j += 1;
                }
                i += 1;
            }
            true
        }

        let terrains = as_slice(&data.terrains);
        let envelope = as_slice(&data.envelope);
        let boundaries = (
            as_slice(&data.boundaries.0),
            as_slice(&data.boundaries.1),
            as_slice(&data.boundaries.2),
        );
        let internal_adjacencies = as_slice(&data.internal_adjacencies);
        let coastals = as_slice(&data.coastals);
        let setup_symbols = as_slice(&data.setup_symbols);
        let num_lands = terrains.len();

        if validate_terrains(terrains)
            && validate_envelope(envelope, &boundaries, num_lands)
            && validate_boundaries(boundaries.0)
            && validate_boundaries(boundaries.1)
            && validate_boundaries(boundaries.2)
            && validate_internal_adjacencies(internal_adjacencies, num_lands)
            && validate_coastals(coastals, num_lands)
            && validate_setup_symbols(setup_symbols, num_lands)
        {
            Some(Self(data))
        } else {
            None
        }
    }

    pub fn layout(&self) -> Rc<Layout> {
        Rc::new(Layout::new(self))
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Terrain {
    Jungle,
    Mountain,
    Sands,
    Wetlands,
    Ocean,
}

impl Terrain {
    const fn from_char(c: char) -> Option<Self> {
        match c {
            'J' => Some(Self::Jungle),
            'M' => Some(Self::Mountain),
            'S' => Some(Self::Sands),
            'W' => Some(Self::Wetlands),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub enum SetupSymbol {
    Dahan,
    Town,
    City,
    Blight,
    Beasts,
    Disease,
}

impl SetupSymbol {
    const fn from_str(s: &str) -> Option<Self> {
        match s.as_bytes() {
            b"Dahan" => Some(Self::Dahan),
            b"Town" => Some(Self::Town),
            b"City" => Some(Self::City),
            b"Blight" => Some(Self::Blight),
            b"Beasts" => Some(Self::Beasts),
            b"Disease" => Some(Self::Disease),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Boundary(pub usize);

impl Boundary {
    pub const MIN: Self = Self(1);
    pub const MAX: Self = Self(6);

    pub fn iter() -> impl DoubleEndedIterator<Item = Self> {
        (Self::MIN.0..=Self::MAX.0).map(Self)
    }

    pub(crate) const fn add_would_overflow(&self, other: &Self) -> bool {
        self.0 + other.0 > Self::MAX.0 + 1
    }
}

#[derive(Debug, Enum, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Edge {
    // We treat the ocean as being Clock12, and work from that
    Clock3,
    Clock6,
    Clock9,
}

#[derive(Debug, Enum, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Corner {
    Clock1,
    Clock5,
    Clock7,
    Clock11,
}

pub struct Rotate<'a> {
    edge_to_edge: EnumMap<Edge, Option<Edge>>,
    edge_to_corner: EnumMap<Edge, Corner>,
    corner_to_edge: EnumMap<Corner, Option<Edge>>,
    corner_to_corner: EnumMap<Corner, Corner>,
    reverse: &'a LazyLock<Self>,
}

impl<'a> Rotate<'a> {
    pub fn edge_to_edge(&self, edge: Edge) -> Option<Edge> {
        self.edge_to_edge[edge]
    }

    pub fn edge_to_corner(&self, edge: Edge) -> Corner {
        self.edge_to_corner[edge]
    }

    pub fn corner_to_edge(&self, corner: Corner) -> Option<Edge> {
        self.corner_to_edge[corner]
    }

    pub fn corner_to_corner(&self, corner: Corner) -> Corner {
        self.corner_to_corner[corner]
    }

    pub fn reverse(&self) -> &Self {
        self.reverse
    }
}

pub static CLOCKWISE: LazyLock<Rotate> = LazyLock::new(|| Rotate {
    edge_to_edge: enum_map! {
        Edge::Clock3 => Some(Edge::Clock6),
        Edge::Clock6 => Some(Edge::Clock9),
        Edge::Clock9 => None,
    },
    edge_to_corner: enum_map! {
        Edge::Clock3 => Corner::Clock5,
        Edge::Clock6 => Corner::Clock7,
        Edge::Clock9 => Corner::Clock11,
    },
    corner_to_edge: enum_map! {
        Corner::Clock1 => Some(Edge::Clock3),
        Corner::Clock5 => Some(Edge::Clock6),
        Corner::Clock7 => Some(Edge::Clock9),
        Corner::Clock11 => None,
    },
    corner_to_corner: enum_map! {
        Corner::Clock1 => Corner::Clock5,
        Corner::Clock5 => Corner::Clock7,
        Corner::Clock7 => Corner::Clock11,
        Corner::Clock11 => Corner::Clock1,
    },
    reverse: &COUNTER_CLOCKWISE,
});

pub static COUNTER_CLOCKWISE: LazyLock<Rotate> = LazyLock::new(|| Rotate {
    edge_to_edge: enum_map! {
        Edge::Clock3 => None,
        Edge::Clock6 => Some(Edge::Clock3),
        Edge::Clock9 => Some(Edge::Clock6),
    },
    edge_to_corner: enum_map! {
        Edge::Clock3 => Corner::Clock1,
        Edge::Clock6 => Corner::Clock5,
        Edge::Clock9 => Corner::Clock7,
    },
    corner_to_edge: enum_map! {
        Corner::Clock1 => None,
        Corner::Clock5 => Some(Edge::Clock3),
        Corner::Clock7 => Some(Edge::Clock6),
        Corner::Clock11 => Some(Edge::Clock9),
    },
    corner_to_corner: enum_map! {
        Corner::Clock1 => Corner::Clock11,
        Corner::Clock5 => Corner::Clock1,
        Corner::Clock7 => Corner::Clock5,
        Corner::Clock11 => Corner::Clock7,
    },
    reverse: &CLOCKWISE,
});

#[derive(Debug, PartialEq, Eq, Hash, Clone, Copy, PartialOrd, Ord)]
pub struct LandNum(pub usize);

pub struct LayoutEdge {
    pub lands: Vec<LandNum>,
    pub boundaries: Vec<Boundary>,
}

impl LayoutEdge {
    fn new(envelope: &[usize], boundaries: &[usize], start: usize, end: usize) -> Self {
        let lands = envelope[start..end + 1]
            .iter()
            .copied()
            .map(LandNum)
            .collect::<Vec<_>>();
        let boundaries = boundaries.iter().copied().map(Boundary).collect::<Vec<_>>();
        debug_assert!(lands.len() == boundaries.len() + 1, "Invalid layout edge");
        Self { lands, boundaries }
    }

    fn iter(&self, rev: bool) -> impl Iterator<Item = LayoutEdgeIterItem> {
        let lands = self.lands.iter().copied();
        let boundaries = self.boundaries.iter().copied();
        let (lands, boundaries, append) = if rev {
            (
                Either::Left(lands.rev()),
                Either::Left(boundaries.rev()),
                Boundary(Boundary::MIN.0 - 1),
            )
        } else {
            (
                Either::Right(lands),
                Either::Right(boundaries),
                Boundary(Boundary::MAX.0 + 1),
            )
        };
        boundaries
            .chain(std::iter::once(append))
            .zip(lands)
            .map(|(boundary, land)| LayoutEdgeIterItem { boundary, land })
    }

    pub(crate) fn link_iter<'a>(
        &'a self,
        other: &'a Self,
    ) -> impl Iterator<Item = (LandNum, LandNum)> + 'a {
        LayoutEdgeLinkIter {
            a: self.iter(false).peekable(),
            b: other.iter(true).peekable(),
        }
    }
}

#[derive(Clone, Copy)]
struct LayoutEdgeIterItem {
    boundary: Boundary,
    land: LandNum,
}

struct LayoutEdgeLinkIter<I: Iterator<Item = LayoutEdgeIterItem>> {
    // `a` goes up in `Boundary` values, `b` goes down
    a: Peekable<I>,
    b: Peekable<I>,
}

impl<I: Iterator<Item = LayoutEdgeIterItem>> Iterator for LayoutEdgeLinkIter<I> {
    type Item = (LandNum, LandNum);

    fn next(&mut self) -> Option<Self::Item> {
        if let Some(a) = self.a.peek().copied()
            && let Some(b) = self.b.peek().copied()
        {
            if a.boundary.add_would_overflow(&b.boundary) {
                self.b.next();
            } else {
                self.a.next();
            }
            Some((a.land, b.land))
        } else {
            #[expect(clippy::debug_assert_with_mut_call, reason = "`.peek` is idempotent")]
            {
                debug_assert!({
                    // One of the iterators is exhausted. The other should be one element away from
                    // being exhausted.
                    let it = if self.a.peek().is_none() {
                        &mut self.b
                    } else {
                        &mut self.a
                    };
                    it.next();
                    it.peek().is_none()
                });
            }
            None
        }
    }
}

pub struct Layout {
    pub edges: EnumMap<Edge, LayoutEdge>,
    pub terrains: HashMap<LandNum, Terrain>,
    pub internal_adjacencies: BTreeMap<LandNum, BTreeSet<LandNum>>,
    pub setup: HashMap<LandNum, Vec<SetupSymbol>>,
}

impl Layout {
    fn new(data: &ValidatedLayoutData) -> Self {
        fn link(
            internal_adjacencies: &mut BTreeMap<LandNum, BTreeSet<LandNum>>,
            i: LandNum,
            j: LandNum,
        ) {
            internal_adjacencies
                .get_mut(&i)
                .expect("Invalid internal adjacency in validated data")
                .insert(j);
        }

        let LayoutData {
            envelope,
            boundaries,
            internal_adjacencies: internal_adjacencies_data,
            terrains,
            coastals,
            setup_symbols: setup,
        } = data.0;

        let corner1 = 0;
        let corner5 = corner1 + boundaries.0.len();
        let corner7 = corner5 + boundaries.1.len();
        let corner11 = corner7 + boundaries.2.len();
        debug_assert_eq!(
            corner11 + 1,
            envelope.len(),
            "Invalid envelope length in validated data"
        );

        let mut internal_adjacencies =
            BTreeMap::from_iter((0..=terrains.len()).map(|i| (LandNum(i), BTreeSet::default())));
        for (i, j) in internal_adjacencies_data
            .iter()
            .copied()
            .chain(coastals.iter().map(|i| (0, *i)))
            .map(|(i, j)| (LandNum(i), LandNum(j)))
        {
            link(&mut internal_adjacencies, i, j);
            link(&mut internal_adjacencies, j, i);
        }

        Self {
            edges: enum_map! {
                Edge::Clock3 => LayoutEdge::new(envelope, &boundaries.0, corner1, corner5),
                Edge::Clock6 => LayoutEdge::new(envelope, &boundaries.1, corner5, corner7),
                Edge::Clock9 => LayoutEdge::new(envelope, &boundaries.2, corner7, corner11),
            },
            terrains: terrains
                .iter()
                .copied()
                .enumerate()
                .map(|(i, c)| {
                    (
                        LandNum(i + 1),
                        Terrain::from_char(c).expect("Invalid terrain char in validated data"),
                    )
                })
                .chain(Some((LandNum(0), Terrain::Ocean)))
                .collect(),
            internal_adjacencies,
            setup: setup
                .iter()
                .enumerate()
                .map(|(i, v)| {
                    (
                        LandNum(i + 1),
                        v.iter()
                            .map(|s| {
                                SetupSymbol::from_str(s)
                                    .expect("Invalid setup symbol in validated data")
                            })
                            .collect(),
                    )
                })
                .chain(Some((LandNum(0), Vec::new())))
                .collect(),
        }
    }

    pub fn corner(&self, corner: Corner) -> LandNum {
        *match corner {
            Corner::Clock1 => self.edges[Edge::Clock3].lands.first(),
            Corner::Clock5 => self.edges[Edge::Clock3].lands.last(),
            Corner::Clock7 => self.edges[Edge::Clock6].lands.last(),
            Corner::Clock11 => self.edges[Edge::Clock9].lands.last(),
        }
        .expect("Invalid layout")
    }
}
