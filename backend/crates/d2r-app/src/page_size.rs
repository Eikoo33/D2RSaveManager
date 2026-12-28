//! Size of a page of a list served by pages (a history, the item search): a number of entries
//! from 1 to a largest size, with a usual size when none is asked for, each list choosing both.

/// Size of a page: from [`PageSize::MIN`] to `LARGEST` entries, `USUAL` when none is asked for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PageSize<const LARGEST: u32, const USUAL: u32>(u32);

impl<const LARGEST: u32, const USUAL: u32> PageSize<LARGEST, USUAL> {
    /// The smallest size of a page.
    pub const MIN: u32 = 1;
    /// The largest size of a page.
    pub const MAX: u32 = LARGEST;
    /// The size of a page when none is asked for.
    pub const DEFAULT: Self = PageSize(USUAL);

    /// A page of `size` entries, none if `size` is not from [`PageSize::MIN`] to
    /// [`PageSize::MAX`].
    pub fn new(size: u32) -> Option<Self> {
        (Self::MIN..=Self::MAX)
            .contains(&size)
            .then_some(PageSize(size))
    }

    /// The number of entries of a page.
    pub fn get(self) -> u32 {
        self.0
    }
}

impl<const LARGEST: u32, const USUAL: u32> Default for PageSize<LARGEST, USUAL> {
    /// [`PageSize::DEFAULT`].
    fn default() -> Self {
        Self::DEFAULT
    }
}

#[cfg(test)]
mod tests {
    use d2r_test_tag::tag;

    use super::PageSize;

    /// From 1 to 5 entries, 3 by default.
    type Small = PageSize<5, 3>;

    #[tag(unit)]
    #[test]
    fn a_page_size_is_from_1_to_its_largest_size() {
        assert_eq!(Small::new(0), None);
        assert_eq!(Small::new(1).map(Small::get), Some(1));
        assert_eq!(Small::new(5).map(Small::get), Some(5));
        assert_eq!(Small::new(6), None);
        assert_eq!((Small::MIN, Small::MAX), (1, 5));
    }

    #[tag(unit)]
    #[test]
    fn a_page_size_not_asked_for_is_the_usual_one() {
        assert_eq!(Small::DEFAULT.get(), 3);
        assert_eq!(Small::default(), Small::DEFAULT);
    }
}
