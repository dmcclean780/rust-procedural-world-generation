mod behaviours;
mod elements;

use crate::engine::{Rule, Tile};
use elements::Material;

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

            fn material_viscosity(self) -> Option<u8> {
                match self {
                    $(Element::$name => <elements::$name as Material>::VISCOSITY),+
                }
            }
        }
    };
}

elements!(Empty, Sand, Stone, Water);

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
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::world::World;
    use rand::{rngs::StdRng, Rng, SeedableRng};

    #[test]
    fn palette_lists_every_element_once_in_order() {
        let labels: Vec<_> = Element::PALETTE.iter().map(|&(_, label)| label).collect();
        assert_eq!(labels, ["Empty", "Sand", "Stone", "Water"]);
        let tiles: Vec<_> = Element::PALETTE.iter().map(|&(tile, _)| tile).collect();
        assert_eq!(tiles, [Element::Empty, Element::Sand, Element::Stone, Element::Water]);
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
    fn only_water_is_a_liquid() {
        assert_eq!(Element::Water.viscosity(), Some(10));
        for e in [Element::Empty, Element::Sand, Element::Stone] {
            assert_eq!(e.viscosity(), None, "{e:?}");
        }
    }

    #[test]
    fn empty_and_default_brush() {
        assert_eq!(Element::EMPTY, Element::Empty);
        assert_eq!(Element::DEFAULT_BRUSH, Element::Sand);
    }

    fn count(w: &World<Element>, e: Element) -> usize {
        w.iter().flat_map(|(_, c)| c.tiles.iter()).filter(|&&t| t == e).count()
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
        assert_eq!((1..=10).filter(|&x| w.tile(x, 8) == Some(Element::Water)).count(), 6);
        assert!((1..=10).all(|x| (4..8).all(|y| w.tile(x, y) == Some(Element::Empty))));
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
            assert_eq!((count(&w, Element::Sand), count(&w, Element::Water)), (sand, water));
        }
    }
}
