use super::{Element, Particle};
use crate::engine::neighborhood::Neighborhood;

/// Room temperature in °C: air always holds it, and it is every element's default resting temperature.
pub const AMBIENT: i16 = 20;

/// Heat flows across a shared side, not a corner.
const SIDES: [(isize, isize); 4] = [(0, 1), (0, -1), (-1, 0), (1, 0)];

/// One heat step for the tile at the centre of `n`: conduct, drift toward its resting temperature, then
/// change element if that crossed a threshold. Air and fixed elements never change.
pub fn step(n: &Neighborhood<Particle>) -> Particle {
    let me = n.tile();
    if me.element == Element::Empty || me.element.fixed() {
        return me;
    }
    transition(me, drift(conduct(me, n), me.element.temperature()))
}

/// Move toward each side neighbour's temperature, scaled by the pair's lower conductivity.
/// Each side truncates on its own, so a poor conductor ignores small gaps (steam in cool water).
fn conduct(me: Particle, n: &Neighborhood<Particle>) -> i16 {
    let (t, k) = (me.temperature as i32, me.element.conductivity() as i32);
    let side = |o: Particle| {
        (o.temperature as i32 - t) * k.min(o.element.conductivity() as i32) / (4 * u8::MAX as i32)
    };
    let flow: i32 = SIDES
        .iter()
        .filter_map(|&(dx, dy)| n.get(dx, dy))
        .map(side)
        .sum();
    (t + flow) as i16
}

/// One degree a tick toward `rest`, so a lone tile lands exactly on it and its chunk can sleep.
/// Resting at its own temperature, not ambient, keeps painted snow frozen and steam hot.
fn drift(t: i16, rest: i16) -> i16 {
    t + (rest - t).signum()
}

/// `me` at temperature `t`: its ABOVE or BELOW element if `t` crossed that threshold.
/// A fixed element takes its own temperature; anything else keeps `t`.
fn transition(me: Particle, t: i16) -> Particle {
    let element = match (me.element.above(), me.element.below()) {
        (Some((at, into)), _) if t > at => into,
        (_, Some((at, into))) if t < at => into,
        _ => me.element,
    };
    let temperature = if element.fixed() {
        element.temperature()
    } else {
        t
    };
    Particle {
        element,
        temperature,
        ..me
    }
}

/// The element colour `rgba`, tinted red above 400°C and toward white-hot above 1200°C.
pub fn glow(rgba: [u8; 4], temperature: i16) -> [u8; 4] {
    // Nearly every tile is cool; this runs per tile per frame.
    if temperature <= 400 {
        return rgba;
    }
    let t = temperature as i32;
    let red = mix(rgba, [255, 60, 0], (t - 400) * 255 / 800);
    mix(red, [255, 220, 150], (t - 1200) * 255 / 300)
}

/// `from` blended toward `to` by `share` out of 255 (clamped); alpha kept.
fn mix(from: [u8; 4], to: [u8; 3], share: i32) -> [u8; 4] {
    let s = share.clamp(0, 255);
    let m = |a: u8, b: u8| (a as i32 + (b as i32 - a as i32) * s / 255) as u8;
    [
        m(from[0], to[0]),
        m(from[1], to[1]),
        m(from[2], to[2]),
        from[3],
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::{Tile, chunk::Chunk, neighborhood::ChunkGrid};
    use crate::sims::falling_sand::Element;

    fn hot(element: Element, temperature: i16) -> Particle {
        Particle {
            temperature,
            ..Particle::at_rest(element)
        }
    }

    /// `me` after one heat step, with `right` beside it and air on its other sides.
    fn step_beside(me: Particle, right: Particle) -> Particle {
        let mut c = Chunk::new(3, 3, 0, 0);
        c.tiles[4] = me;
        c.tiles[5] = right;
        let mut g: ChunkGrid<Particle> = [None; 9];
        g[4] = Some(&c);
        step(&Neighborhood::new(&g, 1, 1))
    }

    fn alone(me: Particle) -> Particle {
        step_beside(me, Particle::EMPTY)
    }

    #[test]
    fn heat_flows_from_hot_to_cold_neighbours_faster_than_it_drifts() {
        assert!(step_beside(hot(Element::Stone, 500), hot(Element::Stone, 20)).temperature < 499);
        assert!(step_beside(hot(Element::Stone, 20), hot(Element::Stone, 500)).temperature > 21);
    }

    #[test]
    fn a_lone_tile_settles_exactly_on_its_resting_temperature_and_stays() {
        for (element, start, rest) in [
            (Element::Stone, 90, AMBIENT),
            (Element::Stone, -40, AMBIENT),
            (Element::Snow, -60, -5),
            (Element::Steam, 180, 110),
        ] {
            let mut t = hot(element, start);
            for _ in 0..200 {
                t = alone(t);
            }
            assert_eq!(t.temperature, rest, "{element:?} from {start}");
            assert_eq!(alone(t), t);
        }
    }

    #[test]
    fn crossing_a_threshold_changes_element_but_keeps_heat_and_motion() {
        let boiled = alone(Particle {
            velocity: (3, -2),
            ..hot(Element::Water, 110)
        });
        assert_eq!((boiled.element, boiled.velocity), (Element::Steam, (3, -2)));
        assert!(boiled.temperature > 100);
        assert_eq!(alone(hot(Element::Steam, 90)).element, Element::Water);
        assert_eq!(alone(hot(Element::Snow, 5)).element, Element::Water);
        assert_eq!(alone(hot(Element::Water, 50)).element, Element::Water);
    }

    #[test]
    fn fire_and_cryo_hold_their_temperature_whatever_touches_them() {
        assert_eq!(Particle::at_rest(Element::Fire).temperature, 800);
        assert_eq!(Particle::at_rest(Element::Cryo).temperature, -100);
        for e in [Element::Fire, Element::Cryo] {
            let t = Particle::at_rest(e);
            assert_eq!(step_beside(t, hot(Element::Water, -50)), t, "{e:?}");
            assert_eq!(step_beside(t, hot(Element::Lava, 1500)), t, "{e:?}");
        }
    }

    #[test]
    fn elements_melt_freeze_set_and_ignite_at_their_thresholds() {
        for (element, t, into) in [
            (Element::Water, -10, Element::Ice),
            (Element::Ice, 5, Element::Water),
            (Element::Stone, 1300, Element::Lava),
            (Element::Lava, 900, Element::Stone),
            (Element::Wood, 310, Element::Fire),
            (Element::Oil, 260, Element::Fire),
            (Element::Alcohol, 360, Element::Fire),
            (Element::Spirit, 310, Element::Fire),
            (Element::Hydrogen, 510, Element::Fire),
        ] {
            assert_eq!(alone(hot(element, t)).element, into, "{element:?} at {t}");
        }
        assert_eq!(
            alone(hot(Element::Oil, 260)).temperature,
            800,
            "fire burns at its own heat"
        );
        assert_eq!(
            alone(Particle::at_rest(Element::Lava)).element,
            Element::Lava,
            "rests molten"
        );
    }

    #[test]
    fn air_never_changes() {
        assert_eq!(
            step_beside(Particle::EMPTY, hot(Element::Stone, 900)),
            Particle::EMPTY
        );
    }

    #[test]
    fn tiles_glow_red_then_white_as_they_heat() {
        let stone = Element::Stone.rgba();
        assert_eq!(glow(stone, 20), stone);
        assert_eq!(glow(stone, 400), stone);
        let red = glow(stone, 1000);
        assert!(red[0] > stone[0] && red[2] < stone[2], "{red:?}");
        let white = glow(stone, 1500);
        assert!(white[1] > red[1], "{white:?}");
    }
}
