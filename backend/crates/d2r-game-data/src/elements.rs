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
