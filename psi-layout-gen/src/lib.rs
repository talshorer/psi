use std::{
    borrow::Cow,
    collections::{BTreeMap, BTreeSet, HashMap, HashSet},
};

use psi_svg::{Segment, UnitSquarePoint, units::RawUnitSquarePoint};
use psi_topology::layout::{Boundary, LandNum, LayoutData, SetupSymbol};
use rand::{Rng as _, SeedableRng as _, seq::SliceRandom};
use rand_chacha::ChaCha20Rng;

mod scatter_debug;

struct Rng {
    inner: ChaCha20Rng,
}

impl Rng {
    const RESOLUTION: u64 = 0xffff_ffff_ffff_ffff;

    fn new(seed: u64) -> Self {
        Self {
            inner: ChaCha20Rng::seed_from_u64(seed),
        }
    }

    fn weighted<'a, T, I>(&mut self, mut choices: I) -> Option<T>
    where
        T: Clone + 'a,
        I: Clone + Iterator<Item = &'a WeightedOption<T>>,
    {
        let total_weight = choices.clone().map(|o| o.weight).sum::<u64>();
        let mut idx = self.next_u64().checked_rem(total_weight)?;
        choices
            .find(|o| {
                if idx < o.weight {
                    true
                } else {
                    idx -= o.weight;
                    false
                }
            })
            .map(|w| &w.value)
            .cloned()
    }

    fn next_u64(&mut self) -> u64 {
        self.inner.next_u64()
    }

    fn next_f64(&mut self) -> f64 {
        (self.next_u64() % Self::RESOLUTION) as f64 / Self::RESOLUTION as f64
    }
}

#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq, PartialOrd, Ord)]
struct ScatterNode(usize);

enum ScatterEdge {
    First,
    Mid,
    Last,
}

#[derive(Default)]
struct Scatter {
    lands: Vec<RawUnitSquarePoint>,
    links: BTreeSet<(ScatterNode, ScatterNode)>,
    legal_links: Vec<WeightedOption<(ScatterNode, ScatterNode)>>,
}

impl Scatter {
    const WEIGHT_RESOLUTION: f64 = 0xffff_ffffu64 as f64;

    fn link_weight(magnitude: f64) -> u64 {
        (Self::WEIGHT_RESOLUTION / (magnitude * magnitude)) as u64
    }

    fn land(&self, idx: ScatterNode) -> RawUnitSquarePoint {
        self.lands[idx.0]
    }

    fn push(&mut self, land: RawUnitSquarePoint) -> ScatterNode {
        let idx = self.lands.len();
        let new = ScatterNode(idx);
        self.lands.push(land);
        for i in (0..idx).map(ScatterNode) {
            self.legal_links.push(WeightedOption {
                value: (i, new),
                weight: Self::link_weight((land - self.land(i)).length()),
            });
        }
        new
    }

    fn remove_legal_link(&mut self, link: (ScatterNode, ScatterNode)) {
        if let Some(idx) = self.legal_links.iter().position(|o| o.value == link) {
            self.legal_links.swap_remove(idx);
        }
    }

    fn push_edge(
        &mut self,
        edge: ScatterEdge,
        boundaries: &[Boundary],
        pos: fn(f64) -> RawUnitSquarePoint,
    ) {
        let last = self.lands.len().checked_sub(1).map(ScatterNode);
        let lands = matches!(edge, ScatterEdge::First)
            .then_some(0.0)
            .into_iter()
            .chain(
                boundaries
                    .iter()
                    .take(boundaries.len() - 1)
                    .zip(boundaries.iter().cycle().skip(1))
                    .map(|(b1, b2)| (b1.0 + b2.0) as f64 / 2.0 / (Boundary::MAX.0 + 1) as f64),
            )
            .chain((!matches!(edge, ScatterEdge::Last)).then_some(1.0))
            .map(pos)
            .collect::<Vec<_>>();
        let mut prev = Vec::from_iter(
            (!matches!(edge, ScatterEdge::First))
                .then_some(last)
                .flatten(),
        );
        for land in lands {
            let idx = self.push(land);
            if let Some(last) = prev.last().copied() {
                self.links.insert((last, idx));
            }
            for prev in &prev {
                self.remove_legal_link((*prev, idx));
            }
            prev.push(idx);
        }
        if matches!(edge, ScatterEdge::Last)
            && let Some(last) = prev.last().copied()
        {
            self.links.insert((ScatterNode(0), last));
            for prev in &prev {
                self.remove_legal_link((ScatterNode(0), *prev));
            }
        }
    }

    fn push_random(&mut self, rng: &mut Rng) {
        self.push(RawUnitSquarePoint::new(rng.next_f64(), rng.next_f64()));
    }

    fn link_random(&mut self, rng: &mut Rng, max_dist: f64) -> bool {
        let min_weight = Self::link_weight(max_dist);
        let Some((idx1, idx2)) =
            rng.weighted(self.legal_links.iter().filter(|w| w.weight > min_weight))
        else {
            return false;
        };
        self.remove_legal_link((idx1, idx2));
        let seg1 = Segment(
            UnitSquarePoint::Raw(self.land(idx1)),
            UnitSquarePoint::Raw(self.land(idx2)),
        );
        if !self.links.iter().cloned().any(|(idx3, idx4)| {
            seg1.crosses(&Segment(
                UnitSquarePoint::Raw(self.land(idx3)),
                UnitSquarePoint::Raw(self.land(idx4)),
            ))
            .is_some()
        }) {
            self.links.insert((idx1, idx2));
        };
        true
    }

    fn linked(&self, sn1: ScatterNode, sn2: ScatterNode) -> bool {
        let key = if sn2.0 > sn1.0 {
            (sn1, sn2)
        } else {
            (sn2, sn1)
        };
        self.links.contains(&key)
    }

    fn to_land_num_map(&self) -> HashMap<ScatterNode, LandNum> {
        let mut mapper = ScatterLandNumMapper::new(self);
        mapper.layer(true, |_, sn| self.land(sn).x == 0.0);
        for max_x in (0..6).map(|i| f64::from(i + 1) * 0.2) {
            mapper.layer(false, |m, sn| {
                m.keys()
                    .any(|sn2| self.linked(sn, *sn2) && self.land(sn).x < max_x)
            });
        }
        assert!(mapper.done());
        mapper.to_land_num
    }
}

struct ScatterLandNumMapper<'a> {
    scatter: &'a Scatter,
    to_land_num: HashMap<ScatterNode, LandNum>,
    unreached: HashSet<ScatterNode>,
}

impl<'a> ScatterLandNumMapper<'a> {
    fn new(scatter: &'a Scatter) -> Self {
        Self {
            scatter,
            to_land_num: HashMap::new(),
            unreached: (0..scatter.lands.len()).map(ScatterNode).collect(),
        }
    }

    fn layer(
        &mut self,
        reverse: bool,
        mut extract_if: impl FnMut(&HashMap<ScatterNode, LandNum>, ScatterNode) -> bool,
    ) {
        let mut layer = self
            .unreached
            .extract_if(|sn| extract_if(&self.to_land_num, *sn))
            .collect::<Vec<_>>();
        layer.sort_by(|sn1, sn2| {
            self.scatter
                .land(*sn1)
                .y
                .total_cmp(&self.scatter.land(*sn2).y)
        });
        if reverse {
            layer.reverse();
        }
        for sn in layer {
            self.to_land_num
                .insert(sn, LandNum(self.to_land_num.len() + 1));
        }
    }

    fn done(&self) -> bool {
        self.unreached.is_empty()
    }
}

#[derive(Clone)]
pub struct DahanDistribution<'a> {
    pub coastal: &'a [usize],
    pub inland: &'a [usize],
}

pub struct WeightedOption<T> {
    pub value: T,
    pub weight: u64,
}

pub struct LayoutGeneratorBalancedWeights<'a> {
    pub envelope_count: &'a [WeightedOption<usize>],
    pub edge_clock3_count: &'a [WeightedOption<usize>],
    pub edge_clock6_count: &'a [WeightedOption<usize>],
    pub dahan_distribution: &'a [WeightedOption<DahanDistribution<'a>>],
}

pub struct LayoutGeneratorUnbalancedWeights<'a> {
    pub coastal_count: &'a [WeightedOption<usize>],
    pub land_count: &'a [WeightedOption<usize>],
    pub edge_land_count: &'a [WeightedOption<usize>],
    pub terrain: &'a [WeightedOption<char>],
}

pub enum LayoutGeneratorBalance<'a> {
    Balanced(LayoutGeneratorBalancedWeights<'a>),
    Unbalanced(LayoutGeneratorUnbalancedWeights<'a>),
}

impl<'a> LayoutGeneratorBalance<'a> {
    fn weighted<T>(rng: &mut Rng, choices: &[WeightedOption<T>]) -> T
    where
        T: Clone + 'a,
    {
        rng.weighted(choices.iter()).unwrap()
    }

    fn coastal_count(&self, rng: &mut Rng) -> usize {
        match self {
            Self::Balanced(_) => 3,
            Self::Unbalanced(weights) => Self::weighted(rng, weights.coastal_count),
        }
    }

    fn land_count(&self, rng: &mut Rng) -> usize {
        match self {
            Self::Balanced(_) => 8,
            Self::Unbalanced(weights) => Self::weighted(rng, weights.land_count),
        }
    }

    fn envelope_counts(&self, rng: &mut Rng) -> [usize; 3] {
        match self {
            Self::Balanced(weights) => {
                for _ in 0..16 {
                    let total = Self::weighted(rng, weights.envelope_count);
                    let clock3 = Self::weighted(rng, weights.edge_clock3_count);
                    let clock6 = Self::weighted(rng, weights.edge_clock6_count);
                    let clock9 = total + 2 - clock3 - clock6;
                    if weights.edge_clock3_count.iter().any(|w| clock9 == w.value) {
                        return [clock3, clock6, clock9];
                    } // else reroll
                }
                panic!("Failed to generate a valid envelope")
            }
            Self::Unbalanced(weights) => [
                Self::weighted(rng, weights.edge_land_count),
                Self::weighted(rng, weights.edge_land_count),
                Self::weighted(rng, weights.edge_land_count),
            ],
        }
    }

    fn terrains(&self, count: usize, rng: &mut Rng) -> Vec<char> {
        let mut terrains = match self {
            Self::Balanced(_) => {
                assert_eq!(count, 8);
                vec!['M', 'M', 'J', 'J', 'S', 'S', 'W', 'W']
            }
            Self::Unbalanced(weights) => (0..count)
                .map(|_| Self::weighted(rng, weights.terrain))
                .collect(),
        };
        terrains.shuffle(&mut rng.inner);
        terrains
    }

    fn dahan_distribution(&self, rng: &mut Rng) -> DahanDistribution<'a> {
        match self {
            Self::Balanced(weights) => Self::weighted(rng, weights.dahan_distribution),
            Self::Unbalanced(_) => {
                // TODO
                DahanDistribution {
                    coastal: &[],
                    inland: &[],
                }
            }
        }
    }

    fn setup_symbols(&self, rng: &mut Rng) -> HashMap<LandNum, (Vec<SetupSymbol>, Vec<LandNum>)> {
        match self {
            Self::Balanced(_) => {
                let city = LandNum(2);
                let blight = LandNum(4 + rng.next_u64() as usize % 2);
                let town = LandNum(6 + rng.next_u64() as usize % 3);
                [
                    (
                        city,
                        (
                            vec![SetupSymbol::City, SetupSymbol::Disease],
                            vec![blight, town],
                        ),
                    ),
                    (blight, (vec![SetupSymbol::Blight], vec![city, town])),
                    (town, (vec![SetupSymbol::Town], vec![city, blight])),
                ]
                .into_iter()
                .collect()
            }
            Self::Unbalanced(_) => {
                // TODO
                HashMap::new()
            }
        }
    }

    const fn add_lowest_beasts(&self) -> bool {
        match self {
            Self::Balanced(_) => true,
            Self::Unbalanced(_) => false,
        }
    }
}

pub struct LayoutGeneratorConfig<'a> {
    pub balance: LayoutGeneratorBalance<'a>,
    pub dist_step: f64,
}

pub struct LayoutGenerator<'a> {
    rng: Rng,
    config: &'a LayoutGeneratorConfig<'a>,
    envelope: Vec<ScatterNode>,
    boundaries: [Vec<Boundary>; 3],
    setup_symbols: HashMap<LandNum, Vec<SetupSymbol>>,
    terrain_constraints: HashMap<LandNum, Vec<LandNum>>,
}

impl<'a> LayoutGenerator<'a> {
    pub fn new(seed: u64, config: &'a LayoutGeneratorConfig<'a>) -> Self {
        Self {
            rng: Rng::new(seed),
            config,
            envelope: Vec::new(),
            boundaries: [Vec::new(), Vec::new(), Vec::new()],
            setup_symbols: HashMap::new(),
            terrain_constraints: HashMap::new(),
        }
    }

    fn push_edge(
        &mut self,
        scatter: &mut Scatter,
        envelope_counts: &[usize],
        edge: usize,
        last: bool,
        pos: fn(f64) -> RawUnitSquarePoint,
    ) {
        let count = envelope_counts[edge];
        self.boundaries[edge] = self.boundaries(count);
        let new_first = scatter.lands.len() - 1;
        let new_last = new_first + count - 1;
        self.envelope.extend((new_first..new_last).map(ScatterNode));
        let scatter_edge = if last {
            ScatterEdge::Last
        } else {
            ScatterEdge::Mid
        };
        scatter.push_edge(scatter_edge, &self.boundaries[edge], pos);
    }

    fn boundaries(&mut self, count: usize) -> Vec<Boundary> {
        let mut options = (1..=6).collect::<Vec<_>>();
        let mut result = (0..(count - 1))
            .map(|_| options.swap_remove(self.rng.next_u64() as usize % options.len()))
            .map(Boundary)
            .collect::<Vec<_>>();
        result.sort_by_key(|b| b.0);
        result
    }

    fn dahan(&mut self, nr_lands: usize, coastals: usize) {
        let distribution = self.config.balance.dahan_distribution(&mut self.rng);
        let mut lands = Vec::new();
        let mut run = |start, end, group: &[usize]| {
            let mut choices = (start..end).map(|i| LandNum(i + 1)).collect::<Vec<_>>();
            for count in group.iter().copied() {
                let idx = self.rng.next_u64() as usize % choices.len();
                let land = choices.swap_remove(idx);
                self.setup_symbols
                    .entry(land)
                    .or_default()
                    .extend(std::iter::repeat_n(SetupSymbol::Dahan, count));
                lands.push(land);
            }
        };
        run(0, coastals, distribution.coastal);
        run(coastals, nr_lands, distribution.inland);
        for land1 in &lands {
            for land2 in &lands {
                if land1 == land2 {
                    continue;
                }
                self.terrain_constraints
                    .entry(*land1)
                    .or_default()
                    .push(*land2);
            }
        }
    }

    fn setup_symbols(&mut self) {
        for (land, (symbols, constraints)) in self.config.balance.setup_symbols(&mut self.rng) {
            self.setup_symbols.entry(land).or_default().extend(symbols);
            self.terrain_constraints
                .entry(land)
                .or_default()
                .extend(constraints);
        }
    }

    fn resolve_terrains(&mut self, nr_lands: usize) -> Vec<char> {
        let mut pool = self.config.balance.terrains(nr_lands, &mut self.rng);
        let mut unassigned = (0..nr_lands)
            .map(|i| LandNum(i + 1))
            .collect::<BTreeSet<_>>();
        let mut assigned = BTreeMap::new();
        while !unassigned.is_empty() {
            let land = unassigned
                .iter()
                .copied()
                .max_by_key(|land| {
                    self.terrain_constraints
                        .get(land)
                        .map(Vec::len)
                        .unwrap_or_default()
                })
                .expect("unassigned is known to be non-empty");
            unassigned.remove(&land);
            let constraints = self
                .terrain_constraints
                .get(&land)
                .map(Vec::as_slice)
                .unwrap_or(&[]);

            let mut options = ['J', 'M', 'S', 'W']
                .into_iter()
                .filter(|t| pool.contains(t))
                .collect::<Vec<_>>();
            for constraint in constraints {
                if let Some(constraint) = assigned.get(constraint) {
                    options.retain(|t| t != constraint);
                }
            }

            let terrain = options[self.rng.next_u64() as usize % options.len()];
            pool.swap_remove(
                pool.iter()
                    .position(|t| *t == terrain)
                    .expect("option missing in pool"),
            );
            assigned.insert(land, terrain);
        }
        assigned
            .into_iter()
            .enumerate()
            .map(|(i, (land, terrain))| {
                assert_eq!(land, LandNum(i + 1));
                terrain
            })
            .collect()
    }

    pub fn generate_layout(&mut self) -> LayoutData {
        let mut scatter = Scatter::default();
        let coastals = self.config.balance.coastal_count(&mut self.rng);
        scatter.push_edge(ScatterEdge::First, &self.boundaries(coastals), |v| {
            RawUnitSquarePoint::new(0.0, v)
        });
        let envelope_counts = self.config.balance.envelope_counts(&mut self.rng);
        self.push_edge(&mut scatter, &envelope_counts, 0, false, |v| {
            RawUnitSquarePoint::new(v, 1.0)
        });
        self.push_edge(&mut scatter, &envelope_counts, 1, false, |v| {
            RawUnitSquarePoint::new(1.0, 1.0 - v)
        });
        self.push_edge(&mut scatter, &envelope_counts, 2, true, |v| {
            RawUnitSquarePoint::new(1.0 - v, 0.0)
        });
        self.envelope.push(ScatterNode(0));
        let nr_lands = self
            .config
            .balance
            .land_count(&mut self.rng)
            .max(scatter.lands.len());
        for _ in 0..(nr_lands - scatter.lands.len()) {
            scatter.push_random(&mut self.rng);
        }
        for max_dist in (0..((f64::sqrt(2.0) / self.config.dist_step).ceil() as u64))
            .map(|i| (i + 1) as f64 * self.config.dist_step)
            .chain(std::iter::once(2.0))
        {
            while scatter.link_random(&mut self.rng, max_dist) {}
        }
        if let Ok(scatter_debug) = std::env::var("PLG_SCATTER_DEBUG") {
            let _ = std::fs::write(scatter_debug, scatter_debug::generate_svg(&scatter));
        }

        self.dahan(nr_lands, coastals);
        self.setup_symbols();
        if self.config.balance.add_lowest_beasts()
            && let Some(land) = (0..nr_lands)
                .map(|i| LandNum(i + 1))
                .find(|land| self.setup_symbols.get(land).is_none_or(Vec::is_empty))
        {
            self.setup_symbols.insert(land, vec![SetupSymbol::Beasts]);
        }
        let terrains = self.resolve_terrains(nr_lands);

        let to_land_num = {
            let to_land_num_map = scatter.to_land_num_map();
            move |sn| to_land_num_map[sn]
        };
        LayoutData {
            envelope: self.envelope.iter().map(&to_land_num).collect(),
            boundaries: (
                Cow::Owned(self.boundaries[0].clone()),
                Cow::Owned(self.boundaries[1].clone()),
                Cow::Owned(self.boundaries[2].clone()),
            ),
            internal_adjacencies: scatter
                .links
                .iter()
                .map(|(i, j)| (to_land_num(i), to_land_num(j)))
                .collect(),
            terrains: Cow::Owned(terrains),
            coastals: Cow::Owned((1..=coastals).map(LandNum).collect()),
            setup_symbols: Cow::Owned(
                (0..nr_lands)
                    .map(|i| {
                        Cow::Owned(
                            self.setup_symbols
                                .get(&LandNum(i + 1))
                                .cloned()
                                .unwrap_or_default(),
                        )
                    })
                    .collect(),
            ), // TODO
        }
    }
}

#[cfg(test)]
mod tests {
    use std::error::Error;

    use psi_topology::layout::ValidatedLayoutData;

    use super::*;

    const CONFIG: LayoutGeneratorConfig = LayoutGeneratorConfig {
        balance: LayoutGeneratorBalance::Balanced(LayoutGeneratorBalancedWeights {
            envelope_count: &[
                WeightedOption {
                    value: 5,
                    weight: 1,
                },
                WeightedOption {
                    value: 6,
                    weight: 6,
                },
                WeightedOption {
                    value: 7,
                    weight: 1,
                },
            ],
            edge_clock3_count: &[
                WeightedOption {
                    value: 2,
                    weight: 4,
                },
                WeightedOption {
                    value: 3,
                    weight: 11,
                },
                WeightedOption {
                    value: 4,
                    weight: 1,
                },
            ],
            edge_clock6_count: &[
                WeightedOption {
                    value: 2,
                    weight: 5,
                },
                WeightedOption {
                    value: 3,
                    weight: 3,
                },
            ],
            dahan_distribution: &[
                WeightedOption {
                    value: DahanDistribution {
                        coastal: &[1, 1],
                        inland: &[2, 2],
                    },
                    weight: 1,
                },
                WeightedOption {
                    value: DahanDistribution {
                        coastal: &[1, 2],
                        inland: &[1, 2],
                    },
                    weight: 14,
                },
            ],
        }),
        dist_step: 0.2,
    };

    #[test]
    fn layout_generator() -> Result<(), Box<dyn Error>> {
        let mut seed_rng = Rng::new(0x900d_f00d_0bad_cafe);
        for _ in 0..1024 {
            let seed = seed_rng.next_u64();
            let generated = LayoutGenerator::new(seed, &CONFIG).generate_layout();
            ValidatedLayoutData::validate(&generated)
                .ok_or_else(|| format!("Seed {seed} generated invalid layout"))?;
        }
        Ok(())
    }
}
