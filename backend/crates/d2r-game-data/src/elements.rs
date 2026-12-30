//! A value for each element of the resistances: fire, cold, lightning and poison.

/// A value for each element of the resistances.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Elements<T> {
    /// Fire.
    pub fire: T,
    /// Cold.
    pub cold: T,
    /// Lightning.
    pub lightning: T,
    /// Poison.
    pub poison: T,
}

impl<T> Elements<T> {
    /// The values `f` makes of each value.
    pub fn map<U>(self, mut f: impl FnMut(T) -> U) -> Elements<U> {
        Elements {
            fire: f(self.fire),
            cold: f(self.cold),
            lightning: f(self.lightning),
            poison: f(self.poison),
        }
    }

    /// The pairs of the values of `self` and `other`, element by element.
    pub fn zip<U>(self, other: Elements<U>) -> Elements<(T, U)> {
        Elements {
            fire: (self.fire, other.fire),
            cold: (self.cold, other.cold),
            lightning: (self.lightning, other.lightning),
            poison: (self.poison, other.poison),
        }
    }
}

#[cfg(test)]
mod tests {
    use d2r_test_tag::tag;

    use super::Elements;

    /// A value for each element, all different.
    const RESISTANCES: Elements<i32> = Elements {
        fire: 10,
        cold: 20,
        lightning: 30,
        poison: 40,
    };

    #[tag(unit)]
    #[test]
    fn map_makes_a_new_value_for_each_element() {
        let texts = RESISTANCES.map(|value| format!("{value}%"));
        let expected = Elements {
            fire: "10%".to_owned(),
            cold: "20%".to_owned(),
            lightning: "30%".to_owned(),
            poison: "40%".to_owned(),
        };
        assert_eq!(texts, expected);
    }

    #[tag(unit)]
    #[test]
    fn zip_pairs_the_two_values_of_each_element() {
        let names = Elements {
            fire: "fire",
            cold: "cold",
            lightning: "lightning",
            poison: "poison",
        };
        let expected = Elements {
            fire: (10, "fire"),
            cold: (20, "cold"),
            lightning: (30, "lightning"),
            poison: (40, "poison"),
        };
        assert_eq!(RESISTANCES.zip(names), expected);
    }
}
