mod behaviours;
mod elements;

use crate::engine::{Action, Rule, Tile, neighborhood::Neighborhood};
use behaviours::reaction::{self, Reaction};
use elements::Material;
use rand::rngs::StdRng;

/// Declares the `Element` enum from a list of element names. Each name must match a
/// struct in `elements` that implements `Material`; that struct defines the element.
macro_rules! elements {
    ($($name:ident),+ $(,)?) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        pub enum Element {
            $($name),+
        }

        impl Element {
            /// Every element with its brush label, in declaration order.
            pub const ALL: &'static [(Element, &'static str)] =
                &[$((Element::$name, <elements::$name as Material>::LABEL)),+];

            fn material_rgba(self) -> [u8; 4] {
                match self {
                    $(Element::$name => <elements::$name as Material>::RGBA),+
                }
            }

            fn material_rules(self) -> &'static [Rule<Element>] {
                match self {
                    $(Element::$name => <elements::$name as Material>::RULES),+
                }
            }

            fn material_density(self) -> u8 {
                match self {
                    $(Element::$name => <elements::$name as Material>::DENSITY),+
                }
            }

            fn material_viscosity(self) -> Option<u8> {
                match self {
                    $(Element::$name => <elements::$name as Material>::VISCOSITY),+
                }
            }
        }
    };
}

elements!(Empty, Sand, Stone, Water, Oil, Alcohol, Spirit);

/// Every reaction, each declared once. The first element of a recipe carries `react`.
const REACTIONS: &[Reaction<Element>] = &[Reaction {
    a: Element::Alcohol,
    b: Element::Water,
    a_becomes: Element::Spirit,
    b_becomes: Element::Spirit,
    chance: 0.05,
}];

/// The reaction rule for falling sand's elements (rules are plain fns, so the table is fixed here).
fn react(n: &Neighborhood<Element>, rng: &mut StdRng) -> Action<Element> {
    reaction::react(REACTIONS, n, rng)
}

impl Tile for Element {
    const EMPTY: Self = Element::Empty;
    const PALETTE: &'static [(Self, &'static str)] = Element::ALL;
    const DEFAULT_BRUSH: Self = Element::Sand;

    fn rgba(self) -> [u8; 4] {
        self.material_rgba()
    }

    fn rules(self) -> &'static [Rule<Self>] {
        self.material_rules()
    }

    fn viscosity(self) -> Option<u8> {
        self.material_viscosity()
    }

    fn density(self) -> u8 {
        self.material_density()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::world::World;
    use rand::{Rng, SeedableRng, rngs::StdRng};

    #[test]
    fn palette_lists_every_element_once_in_order() {
        let labels: Vec<_> = Element::PALETTE.iter().map(|&(_, label)| label).collect();
        assert_eq!(
            labels,
            [
                "Empty", "Sand", "Stone", "Water", "Oil", "Alcohol", "Spirit"
            ]
        );
        let tiles: Vec<_> = Element::PALETTE.iter().map(|&(tile, _)| tile).collect();
        assert_eq!(
            tiles,
            [
                Element::Empty,
                Element::Sand,
                Element::Stone,
                Element::Water,
                Element::Oil,
                Element::Alcohol,
                Element::Spirit
            ]
        );
    }

    #[test]
    fn elements_take_colour_and_rules_from_their_material() {
        assert_eq!(Element::Sand.rgba(), [194, 178, 128, 255]);
        assert_eq!(Element::Stone.rgba(), [128, 128, 128, 255]);
        assert_eq!(Element::Empty.rgba(), [0, 0, 0, 255]);
        assert_eq!(Element::Water.rgba(), [40, 100, 220, 255]);
        assert_eq!(Element::Sand.rules().len(), 2);
        assert_eq!(Element::Water.rules().len(), 3);
        assert!(Element::Stone.rules().is_empty());
        assert!(Element::Empty.rules().is_empty());
    }

    #[test]
    fn liquids_have_a_viscosity_and_solids_do_not() {
        assert_eq!(Element::Water.viscosity(), Some(10));
        assert_eq!(Element::Alcohol.viscosity(), Some(8));
        assert_eq!(Element::Spirit.viscosity(), Some(9));
        for e in [Element::Empty, Element::Sand, Element::Stone] {
            assert_eq!(e.viscosity(), None, "{e:?}");
        }
    }

    #[test]
    fn densities_order_empty_alcohol_oil_spirit_water_sand_stone() {
        let d: Vec<u8> = [
            Element::Empty,
            Element::Alcohol,
            Element::Oil,
            Element::Spirit,
            Element::Water,
            Element::Sand,
            Element::Stone,
        ]
        .iter()
        .map(|e| e.density())
        .collect();
        assert_eq!(d, [0, 70, 80, 85, 100, 160, 255]);
    }

    #[test]
    fn sand_sinks_through_water() {
        let mut w: World<Element> = World::new(8, 8, 1, 2).with_seed(3);
        for x in 0..8 {
            w.set_tile(x, 10, Element::Stone);
        }
        for y in 3..10 {
            w.set_tile(2, y, Element::Stone); // a 1-wide shaft at x = 3
            w.set_tile(4, y, Element::Stone);
        }
        for y in 4..10 {
            w.set_tile(3, y, Element::Water); // 6 deep
        }
        w.set_tile(3, 3, Element::Sand);
        for _ in 0..100 {
            w.update();
        }
        assert_eq!(w.tile(3, 9), Some(Element::Sand), "sand reached the bottom");
        assert!(
            (3..9).all(|y| w.tile(3, y) == Some(Element::Water)),
            "water rose above it"
        );
    }

    /// One `light` tile at the bottom of a 1-wide shaft under 5 `heavy` ends on top.
    fn floats_up_through(light: Element, heavy: Element) {
        let mut w: World<Element> = World::new(8, 8, 1, 2).with_seed(3);
        for x in 0..8 {
            w.set_tile(x, 10, Element::Stone);
        }
        for y in 3..10 {
            w.set_tile(2, y, Element::Stone); // a 1-wide shaft at x = 3
            w.set_tile(4, y, Element::Stone);
        }
        w.set_tile(3, 9, light);
        for y in 4..9 {
            w.set_tile(3, y, heavy);
        }
        for _ in 0..100 {
            w.update();
        }
        assert_eq!(w.tile(3, 4), Some(light), "{light:?} rose to the top");
        assert!(
            (5..10).all(|y| w.tile(3, y) == Some(heavy)),
            "{heavy:?} sank below it"
        );
    }

    #[test]
    fn oil_floats_up_through_water() {
        floats_up_through(Element::Oil, Element::Water);
    }

    #[test]
    fn alcohol_floats_up_through_oil() {
        floats_up_through(Element::Alcohol, Element::Oil);
    }

    #[test]
    fn alcohol_poured_on_water_mixes_into_spirit() {
        let mut w: World<Element> = World::new(8, 8, 2, 2).with_seed(4);
        for x in 0..=11 {
            w.set_tile(x, 10, Element::Stone); // floor
        }
        for y in 0..10 {
            w.set_tile(0, y, Element::Stone); // walls; interior is x 1..=10
            w.set_tile(11, y, Element::Stone);
        }
        for x in 1..=10 {
            for y in 6..=9 {
                w.set_tile(x, y, Element::Water);
            }
            w.set_tile(x, 5, Element::Alcohol);
        }
        for _ in 0..200 {
            w.update();
        }
        let spirit = count(&w, Element::Spirit);
        assert!(
            spirit >= 10,
            "at least half the alcohol mixed: {spirit} spirit"
        );
        assert_eq!(
            10 - count(&w, Element::Alcohol),
            spirit / 2,
            "each pair made two spirit"
        );
    }

    #[test]
    fn alcohol_and_water_mix_two_in_two_out() {
        let mut w: World<Element> = World::new(4, 4, 4, 4).with_seed(9);
        let mut rng = StdRng::seed_from_u64(22);
        for y in 0..12 {
            for x in 0..16 {
                let e = match rng.random_range(0..10) {
                    0..=2 => Element::Alcohol,
                    3..=5 => Element::Water,
                    6 => Element::Stone,
                    _ => Element::Empty,
                };
                w.set_tile(x, y, e);
            }
        }
        for x in -4..20 {
            w.set_tile(x, 15, Element::Stone);
        }
        let liquids = |w: &World<Element>| {
            let (a, wa, s) = (
                count(w, Element::Alcohol),
                count(w, Element::Water),
                count(w, Element::Spirit),
            );
            (a + wa + s, a as isize - wa as isize) // pairs consume one of each
        };
        let start = liquids(&w);
        for _ in 0..200 {
            w.update();
            assert_eq!(liquids(&w), start);
        }
        assert!(count(&w, Element::Spirit) > 0, "some mixing happened");
    }

    #[test]
    fn oil_spreads_less_than_water() {
        assert!(Element::Oil.viscosity() > Element::Water.viscosity());
    }

    #[test]
    fn empty_and_default_brush() {
        assert_eq!(Element::EMPTY, Element::Empty);
        assert_eq!(Element::DEFAULT_BRUSH, Element::Sand);
    }

    fn count(w: &World<Element>, e: Element) -> usize {
        w.iter()
            .flat_map(|(_, c)| c.tiles.iter())
            .filter(|&&t| t == e)
            .count()
    }

    #[test]
    fn water_levels_out_in_a_basin() {
        let mut w: World<Element> = World::new(8, 8, 2, 2).with_seed(5);
        for x in 0..=11 {
            w.set_tile(x, 10, Element::Stone); // floor
        }
        for y in 4..10 {
            w.set_tile(0, y, Element::Stone); // walls; interior is x 1..=10
            w.set_tile(11, y, Element::Stone);
        }
        for x in 1..=4 {
            for y in 4..=7 {
                w.set_tile(x, y, Element::Water); // 16 tiles poured at the left
            }
        }
        for _ in 0..100 {
            w.update();
        }
        assert_eq!(count(&w, Element::Water), 16);
        // 16 tiles over a 10-wide floor: the bottom row is full, 6 sit on top, none higher
        assert!((1..=10).all(|x| w.tile(x, 9) == Some(Element::Water)));
        assert_eq!(
            (1..=10)
                .filter(|&x| w.tile(x, 8) == Some(Element::Water))
                .count(),
            6
        );
        assert!((1..=10).all(|x| (4..8).all(|y| w.tile(x, y) == Some(Element::Empty))));
    }

    /// Ticks until a 4-wide, 8-tall block of water against the left wall of a 12-wide
    /// stone basin is flat: every column's water height within 1 tile of the others.
    fn ticks_to_flat(seed: u64) -> usize {
        let mut w: World<Element> = World::new(8, 8, 2, 2).with_seed(seed);
        for x in 0..=13 {
            w.set_tile(x, 10, Element::Stone); // floor
        }
        for y in 0..10 {
            w.set_tile(0, y, Element::Stone); // walls; interior is x 1..=12
            w.set_tile(13, y, Element::Stone);
        }
        for x in 1..=4 {
            for y in 2..10 {
                w.set_tile(x, y, Element::Water);
            }
        }
        let heights = |w: &World<Element>| -> Vec<usize> {
            (1..=12)
                .map(|x| {
                    (0..10)
                        .filter(|&y| w.tile(x, y) == Some(Element::Water))
                        .count()
                })
                .collect()
        };
        for tick in 0..500 {
            let h = heights(&w);
            if h.iter().max().unwrap() - h.iter().min().unwrap() <= 1 {
                return tick;
            }
            w.update();
        }
        500
    }

    /// Ticks until water poured into the middle of a 24-wide basin, one tile per tick for
    /// 48 ticks (like a held brush), lies flat: column heights within 1 of each other.
    fn pour_ticks_to_flat(seed: u64) -> usize {
        let mut w: World<Element> = World::new(8, 8, 4, 3).with_seed(seed);
        for x in 0..=25 {
            w.set_tile(x, 20, Element::Stone);
        }
        for y in 0..20 {
            w.set_tile(0, y, Element::Stone); // interior is x 1..=24
            w.set_tile(25, y, Element::Stone);
        }
        let heights = |w: &World<Element>| -> Vec<usize> {
            (1..=24)
                .map(|x| {
                    (0..20)
                        .filter(|&y| w.tile(x, y) == Some(Element::Water))
                        .count()
                })
                .collect()
        };
        for tick in 0..1000 {
            if tick < 48 {
                w.set_tile(12, 0, Element::Water);
            } else {
                let h = heights(&w);
                if h.iter().max().unwrap() - h.iter().min().unwrap() <= 1 {
                    return tick;
                }
            }
            w.update();
        }
        1000
    }

    /// Mean over several seeds, so one lucky seed can't decide the result.
    fn mean(f: fn(u64) -> usize) -> f64 {
        (0..8).map(|seed| f(seed) as f64).sum::<f64>() / 8.0
    }

    /// Mean ticks-to-flat before density and the diagonal fallback (seeds 0..8). With
    /// both: block 13.75, pour 87.75.
    const BASELINE_BLOCK: f64 = 13.75;
    const BASELINE_POUR: f64 = 105.875;

    #[test]
    fn poured_water_levels_faster_than_before() {
        let (block, pour) = (mean(ticks_to_flat), mean(pour_ticks_to_flat));
        println!(
            "ticks to flat: block {block} (was {BASELINE_BLOCK}), pour {pour} (was {BASELINE_POUR})"
        );
        assert!(pour < BASELINE_POUR, "the mound case must improve");
        assert!(block <= BASELINE_BLOCK, "the block case must not regress");
    }

    #[test]
    fn sand_and_water_are_conserved_together() {
        let mut w: World<Element> = World::new(4, 4, 4, 4).with_seed(8);
        let mut rng = StdRng::seed_from_u64(21);
        for y in 0..12 {
            for x in 0..16 {
                let e = match rng.random_range(0..10) {
                    0..=2 => Element::Sand,
                    3..=5 => Element::Water,
                    6 => Element::Stone,
                    _ => Element::Empty,
                };
                w.set_tile(x, y, e);
            }
        }
        for x in -4..20 {
            w.set_tile(x, 15, Element::Stone);
        }
        let (sand, water) = (count(&w, Element::Sand), count(&w, Element::Water));
        for _ in 0..200 {
            w.update();
            assert_eq!(
                (count(&w, Element::Sand), count(&w, Element::Water)),
                (sand, water)
            );
        }
    }
}
