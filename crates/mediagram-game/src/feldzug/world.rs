//! The map as data: regions (R1, R11), territories and the links an attack or a
//! fortify move may cross (R17, R23). The rules know a map only through this.

use serde::Deserialize;

use super::Land;

/// A region (the original's continent): held whole at the start of a turn, it pays `bonus` armies (R11).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Region {
    /// The region's name as players read it.
    pub name: String,
    /// Armies for holding all of it at the start of a turn (R11).
    pub bonus: u8,
}

/// A territory and the region it lies in.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Territory {
    /// The territory's name as players read it.
    pub name: String,
    /// The index of its region.
    pub region: u8,
}

/// A whole map: every land linked to at least one other, all of them reachable from each other.
#[derive(Debug, Clone)]
pub struct World {
    /// The regions, by index.
    pub regions: Vec<Region>,
    /// The territories, by index: a [`Land`] is an index here.
    pub lands: Vec<Territory>,
    /// Each link once, as written in the source; a link goes both ways.
    pub links: Vec<(Land, Land)>,
    neighbours: Vec<Vec<Land>>,
}

#[derive(Deserialize)]
struct Source {
    regions: Vec<Region>,
    lands: Vec<Territory>,
    links: Vec<(Land, Land)>,
}

impl World {
    /// A map, or why it cannot be played: a link to a missing land, a land linked to itself, a link given twice,
    /// a land in a missing region, a land with no link, or lands no path reaches.
    pub fn new(regions: Vec<Region>, lands: Vec<Territory>, links: Vec<(Land, Land)>) -> Result<World, String> {
        let n = lands.len();
        if n == 0 || n > usize::from(Land::MAX) + 1 {
            return Err(format!("a map needs 1 to 256 lands, not {n}"));
        }
        if let Some(t) = lands.iter().find(|t| usize::from(t.region) >= regions.len()) {
            return Err(format!("{} lies in region {}, which does not exist", t.name, t.region));
        }
        if let Some(empty) = (0..regions.len()).find(|&r| !lands.iter().any(|t| usize::from(t.region) == r)) {
            return Err(format!("no territory lies in {}, so it would pay everyone", regions[empty].name));
        }
        let mut neighbours = vec![Vec::new(); n];
        for &(a, b) in &links {
            if usize::from(a.max(b)) >= n {
                return Err(format!("the link {a}-{b} leads to a land that does not exist"));
            }
            if a == b {
                return Err(format!("land {a} is linked to itself"));
            }
            if neighbours[usize::from(a)].contains(&b) {
                return Err(format!("the link {a}-{b} is given twice"));
            }
            neighbours[usize::from(a)].push(b);
            neighbours[usize::from(b)].push(a);
        }
        if let Some(lonely) = neighbours.iter().position(Vec::is_empty) {
            return Err(format!("{} has no link", lands[lonely].name));
        }
        neighbours.iter_mut().for_each(|list| list.sort_unstable());
        let world = World { regions, lands, links, neighbours };
        let reached = world.reachable_from(0);
        match reached.iter().position(|&r| !r) {
            Some(cut_off) => Err(format!("no path leads from {} to {}", world.lands[0].name, world.lands[cut_off].name)),
            None => Ok(world),
        }
    }

    /// A map in the JSON the map tools write; fields the rules do not use (where a land sits) are ignored.
    pub fn from_json(text: &str) -> Result<World, String> {
        let source: Source = serde_json::from_str(text).map_err(|e| e.to_string())?;
        World::new(source.regions, source.lands, source.links)
    }

    /// The lands linked to `land`, in index order.
    pub fn neighbours(&self, land: Land) -> &[Land] {
        &self.neighbours[usize::from(land)]
    }

    /// `a` and `b` touch: an attack or a fortify move may cross between them (R17, R23).
    pub fn linked(&self, a: Land, b: Land) -> bool {
        self.neighbours(a).contains(&b)
    }

    /// The territories of `region`, in index order.
    pub fn lands_in(&self, region: u8) -> impl Iterator<Item = Land> + '_ {
        (0..self.lands.len()).filter(move |&l| self.lands[l].region == region).map(|l| l as Land)
    }

    fn reachable_from(&self, start: Land) -> Vec<bool> {
        let mut seen = vec![false; self.lands.len()];
        let mut todo = vec![start];
        seen[usize::from(start)] = true;
        while let Some(land) = todo.pop() {
            for &next in self.neighbours(land) {
                if !std::mem::replace(&mut seen[usize::from(next)], true) {
                    todo.push(next);
                }
            }
        }
        seen
    }
}

/// Feldzug's own map, as `tools/feldzug-map/make_map.py` writes it: the original's structure, our shapes and names.
pub fn world() -> &'static std::sync::Arc<World> {
    static WORLD: std::sync::LazyLock<std::sync::Arc<World>> = std::sync::LazyLock::new(|| {
        let text = include_str!("../../maps/feldzug-world.json");
        std::sync::Arc::new(World::from_json(text).expect("maps/feldzug-world.json is a valid map"))
    });
    &WORLD
}

/// Six lands for the rules' tests: "West" (lands 0–2, bonus 2) and "Ost" (lands 3–5, bonus 3), joined by 2-3.
#[cfg(test)]
pub(crate) fn small_world() -> std::sync::Arc<World> {
    let regions = vec![Region { name: "West".into(), bonus: 2 }, Region { name: "Ost".into(), bonus: 3 }];
    let lands = (0..6).map(|i| Territory { name: format!("Land {i}"), region: u8::from(i >= 3) }).collect();
    let links = vec![(0, 1), (0, 2), (1, 2), (2, 3), (3, 4), (3, 5), (4, 5)];
    std::sync::Arc::new(World::new(regions, lands, links).expect("the small world is a valid map"))
}
