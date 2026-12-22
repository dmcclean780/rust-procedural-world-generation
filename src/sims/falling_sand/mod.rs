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
        }
    };
}

elements!(Empty, Sand, Stone);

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
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn palette_lists_every_element_once_in_order() {
        let labels: Vec<_> = Element::PALETTE.iter().map(|&(_, label)| label).collect();
        assert_eq!(labels, ["Empty", "Sand", "Stone"]);
        let tiles: Vec<_> = Element::PALETTE.iter().map(|&(tile, _)| tile).collect();
        assert_eq!(tiles, [Element::Empty, Element::Sand, Element::Stone]);
    }

    #[test]
    fn elements_take_colour_and_rules_from_their_material() {
        assert_eq!(Element::Sand.rgba(), [194, 178, 128, 255]);
        assert_eq!(Element::Stone.rgba(), [128, 128, 128, 255]);
        assert_eq!(Element::Empty.rgba(), [0, 0, 0, 255]);
        assert_eq!(Element::Sand.rules().len(), 2);
        assert!(Element::Stone.rules().is_empty());
        assert!(Element::Empty.rules().is_empty());
    }

    #[test]
    fn empty_and_default_brush() {
        assert_eq!(Element::EMPTY, Element::Empty);
        assert_eq!(Element::DEFAULT_BRUSH, Element::Sand);
    }
}
