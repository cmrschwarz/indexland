use core::marker::PhantomData;

use crate::Idx;

#[derive(Clone)]
pub struct IndexEnumerate<I, BaseIter> {
    next_idx: usize,
    base_iter: BaseIter,
    _phantom: PhantomData<I>,
}

impl<I, BaseIter: Iterator> IndexEnumerate<I, BaseIter> {
    /// Pairs each element of `base_iter` with its index, starting at `start`.
    pub fn new<IntoBaseIter: IntoIterator<IntoIter = BaseIter>>(
        start: I,
        base_iter: IntoBaseIter,
    ) -> Self
    where
        I: Idx,
    {
        Self {
            next_idx: start.into_usize(),
            base_iter: base_iter.into_iter(),
            _phantom: PhantomData,
        }
    }

    /// Like [`IndexEnumerate::new`], but takes the index of the first element
    /// as a `usize`. Unlike `I`, this can represent the one-past-the-end index
    /// of an enum, which may be the start of an empty range.
    pub(crate) fn new_usize<IntoBaseIter: IntoIterator<IntoIter = BaseIter>>(
        start: usize,
        base_iter: IntoBaseIter,
    ) -> Self {
        Self {
            next_idx: start,
            base_iter: base_iter.into_iter(),
            _phantom: PhantomData,
        }
    }
}

impl<I, BaseIter: core::fmt::Debug> core::fmt::Debug for IndexEnumerate<I, BaseIter> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("IndexEnumerate")
            .field("next_idx", &self.next_idx)
            .field("base_iter", &self.base_iter)
            .finish()
    }
}

impl<I, BaseIter: Default> Default for IndexEnumerate<I, BaseIter> {
    fn default() -> Self {
        Self {
            next_idx: 0,
            base_iter: BaseIter::default(),
            _phantom: PhantomData,
        }
    }
}

impl<I, It: Iterator> Iterator for IndexEnumerate<I, It>
where
    I: Idx,
{
    type Item = (I, It::Item);

    #[inline]
    fn next(&mut self) -> Option<Self::Item> {
        let value = self.base_iter.next()?;
        let idx = self.next_idx;
        self.next_idx = idx + 1;
        Some((I::from_usize(idx), value))
    }

    #[inline]
    fn size_hint(&self) -> (usize, Option<usize>) {
        self.base_iter.size_hint()
    }

    #[inline]
    fn count(self) -> usize
    where
        Self: Sized,
    {
        self.base_iter.count()
    }

    #[inline]
    fn nth(&mut self, n: usize) -> Option<Self::Item> {
        let value = self.base_iter.nth(n)?;
        let idx = self.next_idx + n;
        self.next_idx = idx + 1;
        Some((I::from_usize(idx), value))
    }
}

impl<I, It> DoubleEndedIterator for IndexEnumerate<I, It>
where
    I: Idx,
    It: ExactSizeIterator + DoubleEndedIterator,
{
    #[inline]
    fn next_back(&mut self) -> Option<Self::Item> {
        let value = self.base_iter.next_back()?;
        let len = self.base_iter.len();
        Some((I::from_usize(self.next_idx + len), value))
    }

    #[inline]
    fn nth_back(&mut self, n: usize) -> Option<Self::Item> {
        let value = self.base_iter.nth_back(n)?;
        let len = self.base_iter.len();
        Some((I::from_usize(self.next_idx + len), value))
    }
}

impl<I: Idx, It: ExactSizeIterator> ExactSizeIterator for IndexEnumerate<I, It> {
    #[inline]
    fn len(&self) -> usize {
        self.base_iter.len()
    }
}

impl<I: Idx, It: core::iter::FusedIterator> core::iter::FusedIterator for IndexEnumerate<I, It> {}

#[cfg(test)]
mod test {
    use super::IndexEnumerate;

    #[test]
    fn nth() {
        let mut it = IndexEnumerate::<u32, _>::new(0, [10, 11, 12, 13]);
        assert_eq!(it.nth(1), Some((1, 11)));
        assert_eq!(it.next(), Some((2, 12)));
    }

    #[cfg(feature = "std")]
    #[test]
    fn no_overflow_in_enum() {
        use crate::enum_index_array;
        use indexland_derive::Idx;
        use std::vec::Vec;

        #[derive(Idx)]
        enum Foo {
            A,
            B,
            C,
        }

        let arr = enum_index_array![
            Foo::A => 0,
            Foo::B => 1,
            Foo::C => 2,
        ];

        assert_eq!(
            arr.into_iter_enumerated().collect::<Vec<_>>(),
            [0, 1, 2].map(|x| (x, x))
        );
    }
}
