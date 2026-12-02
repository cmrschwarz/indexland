//! Wrappers around [`Range`](`core::ops::Range`),
//! [`RangeInclusive`](`core::ops::RangeInclusive`),
//! and [`RangeFrom`](`core::ops::RangeFrom`)
//! that allow for [`Idx`] based iteration.
//!
//! Ideally these wouldn't have to exist but unfortunately
//! [`core::iter::Step`] is unstable so we cannot implement it for [`Idx`].
//! This means that you cannot iterate over a [`Range<Idx>`].
//! [`IndexRange`] implements iteration for [`Idx`] types and adds
//! conversions to and from [`Range`].
//!
//! You normally don't need this but it's there for you if you do.
//!
//! ## Motivating Example
//! ```compile_fail
//! use indexland::{Idx, IndexVec};
//!
//! #[derive(Idx)]
//! struct MyId(u32);
//!
//! // !! Ranged iteration for custom types does **not** compile in stable Rust.
//! for i in MyId(1)..MyId(3) {
//!     println!("{i}");
//! }
//! ```
//!
//! ## Fix using [`IndexRangeBounds`]:
//! ```
//! use indexland::{Idx, IndexRangeBounds, IndexVec};
//!
//! #[derive(Idx)]
//! struct MyId(u32);
//!
//! // `index_range` is provided by the `IndexRangeBounds` extension trait
//! for i in (MyId(1)..MyId(3)).index_range() {
//!     println!("{i}");
//! }
//! ```
//!
//! ## Alternative for Collections
//! ```
//! # #![cfg(feature="derive")]
//! use indexland::{Idx, IndexVec};
//!
//! #[derive(Idx)]
//! struct MyId(u32);
//!
//! // example values
//! let myvec: IndexVec<MyId, i32> = IndexVec::from_iter(0..10);
//! let start = MyId(1);
//! let end = MyId(3);
//!
//! // Where applicable, this is the recommended style.
//! for (i, &v) in myvec.iter_enumerated_range(start..end) {
//!     println!("myvec[{i}] = {v}");
//! }
//! ```
use crate::Idx;
use core::{
    marker::PhantomData,
    ops::{
        Add, Bound, Range, RangeBounds, RangeFrom, RangeFull, RangeInclusive, RangeTo,
        RangeToInclusive,
    },
};

pub trait IndexRangeBounds<I>: RangeBounds<I> {
    type BaseRange: IndexRangeBounds<I>;
    type IndexRange: IndexRangeBounds<I>;
    type UsizeRange: IndexRangeBounds<usize>;
    fn base_range(self) -> Self::BaseRange;
    fn index_range(self) -> Self::IndexRange;
    fn usize_range(self) -> Self::UsizeRange;
    fn canonicalize(self, len: usize) -> Range<usize>;
}

/// Mirror of [`core::ops::Range`].
/// See this module's [documentation](self) for justification.
#[derive(Clone, Default, PartialEq, Eq, Hash)] // not `Copy`, mirroring std
pub struct IndexRange<I> {
    pub start: I,
    pub end: I,
}

/// Mirror of [`core::ops::RangeInclusive`].
/// See this module's [documentation](self) for justification.
/// Note: there's no way for us to implement
/// `From<IndexRangeInclusive<I>> for RangeInclusive<I>`
/// as there's unfortunately no way to construct an exhausted inclusive range
/// for an `I` that does not implement [`Step`](core::iter::Step).
// NB: the above holds even if we tried to implement this by wrapping
// `RangeInclusive<I>` itself. Then there's no way for us to
// correctly implement `Iterator`.
#[derive(Clone, Default, PartialEq, Eq, Hash)] // not `Copy`, mirroring std
pub struct IndexRangeInclusive<I> {
    pub start: I,
    pub end: I,
    // when iterating this range, once the end element was reported this range
    // becomes exclusive so iteration stops
    pub exclusive: bool,
}

/// Mirror of [`core::ops::RangeFrom`].
/// See this module's [documentation](self) for justification.
///
/// *Note*: Overflow in the [`Iterator`] implementation (when the contained
/// data type reaches its numerical limit) is allowed to panic, wrap, or
/// saturate. This behavior is defined by the implementation of the
/// [`AddAssign`](core::ops::AddAssign)
/// trait of the underlying [`Idx`]. For primitive integers, this follows
/// the normal rules, and respects the overflow checks
/// profile (panic in debug, wrap in release). Note also
/// that overflow happens earlier than you might assume: the overflow happens
/// in the call to `next` that yields the maximum value, as the range must be
/// set to a state to yield the next value.
#[derive(Clone, Default, PartialEq, Eq, Hash)] // not `Copy`, mirroring std
pub struct IndexRangeFrom<I> {
    pub start: I,
}

impl<I> IndexRange<I> {
    pub fn new(r: Range<I>) -> Self {
        Self {
            start: r.start,
            end: r.end,
        }
    }
}
impl<I> From<Range<I>> for IndexRange<I> {
    fn from(r: Range<I>) -> Self {
        IndexRange {
            start: r.start,
            end: r.end,
        }
    }
}
impl<I> From<IndexRange<I>> for Range<I> {
    fn from(r: IndexRange<I>) -> Self {
        Range {
            start: r.start,
            end: r.end,
        }
    }
}

impl<I> IndexRangeInclusive<I> {
    pub fn new(r: RangeInclusive<I>) -> Self
    where
        I: Copy,
    {
        Self {
            start: *r.start(),
            end: *r.end(),
            exclusive: matches!(r.end_bound(), Bound::Excluded(_)),
        }
    }
}

/// We unfortunately cannot implement the reverse:
/// `impl<I> From<IndexRangeInclusive<I>> for RangeInclusive<I>`
/// because there's no way to construct a [`RangeInclusive`] in it's exhausted
/// state for non [`Step`](core::iter::Step) indices.
impl<I> From<RangeInclusive<I>> for IndexRangeInclusive<I>
where
    I: Copy,
{
    fn from(r: RangeInclusive<I>) -> Self {
        IndexRangeInclusive::new(r)
    }
}

impl<I> IndexRangeFrom<I> {
    pub fn new(r: RangeFrom<I>) -> Self {
        Self { start: r.start }
    }
}
impl<I> From<RangeFrom<I>> for IndexRangeFrom<I> {
    fn from(r: RangeFrom<I>) -> Self {
        IndexRangeFrom { start: r.start }
    }
}
impl<I> From<IndexRangeFrom<I>> for RangeFrom<I> {
    fn from(r: IndexRangeFrom<I>) -> Self {
        RangeFrom { start: r.start }
    }
}

impl<I> RangeBounds<I> for IndexRange<I> {
    fn start_bound(&self) -> Bound<&I> {
        Bound::Included(&self.start)
    }
    fn end_bound(&self) -> Bound<&I> {
        Bound::Excluded(&self.end)
    }
}
impl<I: Idx> IndexRangeBounds<I> for IndexRange<I> {
    type BaseRange = Range<I>;
    type IndexRange = IndexRange<I>;
    type UsizeRange = Range<usize>;
    #[inline]
    fn base_range(self) -> Self::BaseRange {
        Range::from(self)
    }
    #[inline]
    fn index_range(self) -> Self::IndexRange {
        self
    }
    #[inline]
    fn usize_range(self) -> Self::UsizeRange {
        Range {
            start: self.start.into_usize(),
            end: self.end.into_usize(),
        }
    }
    #[inline]
    fn canonicalize(self, _len: usize) -> Range<usize> {
        self.usize_range()
    }
}

impl<I> RangeBounds<I> for IndexRangeInclusive<I> {
    fn start_bound(&self) -> Bound<&I> {
        Bound::Included(&self.start)
    }
    fn end_bound(&self) -> Bound<&I> {
        if self.exclusive {
            Bound::Excluded(&self.end)
        } else {
            Bound::Included(&self.end)
        }
    }
}
impl<I: Idx> IndexRangeBounds<I> for IndexRangeInclusive<I> {
    type BaseRange = IndexRangeInclusive<I>;
    type IndexRange = IndexRangeInclusive<I>;
    type UsizeRange = IndexRangeInclusive<usize>;
    /// !NOTE: this is a hack. Unfortunately, there's no way to construct an
    /// exhaustive [`RangeInclusive`] for a T that isn't `Step`, which we can't
    /// implement for `Idx` because it is unstable.
    #[inline]
    fn base_range(self) -> Self::BaseRange {
        self
    }
    #[inline]
    fn index_range(self) -> Self::IndexRange {
        self
    }
    #[inline]
    fn usize_range(self) -> Self::UsizeRange {
        IndexRangeInclusive {
            start: self.start.into_usize(),
            end: self.end.into_usize(),
            exclusive: self.exclusive,
        }
    }
    #[inline]
    fn canonicalize(self, _len: usize) -> Range<usize> {
        Range {
            start: self.start.into_usize(),
            end: self.end.into_usize() + usize::from(!self.exclusive),
        }
    }
}

impl<I> RangeBounds<I> for IndexRangeFrom<I> {
    fn start_bound(&self) -> Bound<&I> {
        Bound::Included(&self.start)
    }
    fn end_bound(&self) -> Bound<&I> {
        Bound::Unbounded
    }
}
impl<I: Idx> IndexRangeBounds<I> for IndexRangeFrom<I> {
    type BaseRange = RangeFrom<I>;
    type IndexRange = IndexRangeFrom<I>;
    type UsizeRange = RangeFrom<usize>;
    #[inline]
    fn base_range(self) -> Self::BaseRange {
        RangeFrom::from(self)
    }
    #[inline]
    fn index_range(self) -> Self::IndexRange {
        self
    }
    #[inline]
    fn usize_range(self) -> Self::UsizeRange {
        RangeFrom {
            start: self.start.into_usize(),
        }
    }
    #[inline]
    fn canonicalize(self, len: usize) -> Range<usize> {
        Range {
            start: self.start.into_usize(),
            end: len,
        }
    }
}

impl<I: Idx> IndexRangeBounds<I> for Range<I> {
    type BaseRange = Range<I>;
    type IndexRange = IndexRange<I>;
    type UsizeRange = Range<usize>;
    #[inline]
    fn base_range(self) -> Self::BaseRange {
        self
    }
    #[inline]
    fn index_range(self) -> Self::IndexRange {
        IndexRange::from(self)
    }
    #[inline]
    fn usize_range(self) -> Self::UsizeRange {
        Range {
            start: self.start.into_usize(),
            end: self.end.into_usize(),
        }
    }
    #[inline]
    fn canonicalize(self, _len: usize) -> Range<usize> {
        self.usize_range()
    }
}

impl<I: Idx> IndexRangeBounds<I> for RangeInclusive<I> {
    type BaseRange = RangeInclusive<I>;
    type IndexRange = IndexRangeInclusive<I>;
    type UsizeRange = RangeInclusive<usize>;
    #[inline]
    fn base_range(self) -> Self::BaseRange {
        self
    }
    #[inline]
    fn index_range(self) -> Self::IndexRange {
        IndexRangeInclusive::from(self)
    }
    #[inline]
    fn usize_range(self) -> Self::UsizeRange {
        let mut range = RangeInclusive::new(self.start().into_usize(), self.end().into_usize());
        if matches!(self.end_bound(), Bound::Excluded(_)) {
            if range.start() != range.end() {
                return RangeInclusive::new(*range.start(), *range.end() - 1);
            }
            let _ = range.next();
            return range;
        }
        range
    }
    #[inline]
    fn canonicalize(self, _len: usize) -> Range<usize> {
        Range {
            start: self.start().into_usize(),
            end: self.end().into_usize()
                + usize::from(matches!(self.end_bound(), Bound::Included(_))),
        }
    }
}

impl<I: Idx> IndexRangeBounds<I> for RangeFrom<I> {
    type BaseRange = RangeFrom<I>;
    type IndexRange = IndexRangeFrom<I>;
    type UsizeRange = RangeFrom<usize>;
    #[inline]
    fn base_range(self) -> Self::BaseRange {
        self
    }
    #[inline]
    fn index_range(self) -> Self::IndexRange {
        IndexRangeFrom::from(self)
    }
    #[inline]
    fn usize_range(self) -> Self::UsizeRange {
        RangeFrom {
            start: self.start.into_usize(),
        }
    }
    #[inline]
    fn canonicalize(self, len: usize) -> Range<usize> {
        Range {
            start: self.start.into_usize(),
            end: len,
        }
    }
}

impl<I: Idx> IndexRangeBounds<I> for RangeTo<I> {
    type BaseRange = RangeTo<I>;
    type IndexRange = RangeTo<I>;
    type UsizeRange = RangeTo<usize>;
    #[inline]
    fn base_range(self) -> Self::BaseRange {
        self
    }
    #[inline]
    fn index_range(self) -> Self::IndexRange {
        self
    }
    #[inline]
    fn usize_range(self) -> Self::UsizeRange {
        RangeTo {
            end: self.end.into_usize(),
        }
    }
    #[inline]
    fn canonicalize(self, _len: usize) -> Range<usize> {
        Range {
            start: 0,
            end: self.end.into_usize(),
        }
    }
}

impl<I: Idx> IndexRangeBounds<I> for RangeToInclusive<I> {
    type BaseRange = RangeToInclusive<I>;
    type IndexRange = RangeToInclusive<I>;
    type UsizeRange = RangeToInclusive<usize>;

    #[inline]
    fn base_range(self) -> Self::BaseRange {
        self
    }
    #[inline]
    fn index_range(self) -> Self::IndexRange {
        self
    }
    #[inline]
    fn usize_range(self) -> Self::UsizeRange {
        RangeToInclusive {
            end: self.end.into_usize(),
        }
    }
    #[inline]
    fn canonicalize(self, _len: usize) -> Range<usize> {
        Range {
            start: 0,
            end: self.end.into_usize() + 1,
        }
    }
}

impl<I> IndexRangeBounds<I> for RangeFull {
    type BaseRange = RangeFull;
    type IndexRange = RangeFull;
    type UsizeRange = RangeFull;
    #[inline]
    fn base_range(self) -> Self::BaseRange {
        Self
    }
    #[inline]
    fn index_range(self) -> Self::IndexRange {
        Self
    }
    #[inline]
    fn usize_range(self) -> Self::UsizeRange {
        Self
    }
    #[inline]
    fn canonicalize(self, len: usize) -> Range<usize> {
        Range { start: 0, end: len }
    }
}

impl<I: Idx> Iterator for IndexRange<I> {
    type Item = I;
    #[inline]
    fn next(&mut self) -> Option<I> {
        let start = self.start.into_usize();
        if start >= self.end.into_usize() {
            return None;
        }
        let curr = self.start;
        self.start = I::from_usize(start + 1);
        Some(curr)
    }
    #[inline]
    fn size_hint(&self) -> (usize, Option<usize>) {
        let len = self
            .end
            .into_usize()
            .saturating_sub(self.start.into_usize());
        (len, Some(len))
    }
}
impl<I: Idx> DoubleEndedIterator for IndexRange<I> {
    #[inline]
    fn next_back(&mut self) -> Option<Self::Item> {
        let end = self.end.into_usize();
        if self.start.into_usize() >= end {
            return None;
        }
        self.end = I::from_usize(end - 1);
        Some(self.end)
    }
}
impl<I: Idx> ExactSizeIterator for IndexRange<I> {}
impl<I: Idx> core::iter::FusedIterator for IndexRange<I> {}

impl<I: Idx> IndexRangeInclusive<I> {
    fn remaining(&self) -> usize {
        if self.exclusive {
            return 0;
        }
        (self.end.into_usize() + 1).saturating_sub(self.start.into_usize())
    }
}
impl<I: Idx> Iterator for IndexRangeInclusive<I> {
    type Item = I;
    #[inline]
    fn next(&mut self) -> Option<I> {
        let start = self.start.into_usize();
        let end = self.end.into_usize();
        if self.exclusive || start > end {
            return None;
        }
        let curr = self.start;
        if start == end {
            self.exclusive = true;
        } else {
            self.start = I::from_usize(start + 1);
        }
        Some(curr)
    }
    #[inline]
    fn size_hint(&self) -> (usize, Option<usize>) {
        let len = self.remaining();
        (len, Some(len))
    }
}
impl<I: Idx> DoubleEndedIterator for IndexRangeInclusive<I> {
    #[inline]
    fn next_back(&mut self) -> Option<Self::Item> {
        let start = self.start.into_usize();
        let end = self.end.into_usize();
        if self.exclusive || start > end {
            return None;
        }
        let curr = self.end;
        if start == end {
            self.exclusive = true;
        } else {
            self.end = I::from_usize(end - 1);
        }
        Some(curr)
    }
}
impl<I: Idx> ExactSizeIterator for IndexRangeInclusive<I> {}
impl<I: Idx> core::iter::FusedIterator for IndexRangeInclusive<I> {}

impl<I: Idx + Add<Output = I>> Iterator for IndexRangeFrom<I> {
    type Item = I;
    #[inline]
    fn next(&mut self) -> Option<I> {
        let curr = self.start;
        // NOTE: this might overflow or wrap. This is intentional and the
        // same that std does.
        self.start = self.start + I::ONE;
        Some(curr)
    }
}

/// Iterator over the indices of a sequence, returned by e.g.
/// [`IndexSlice::indices`](crate::IndexSlice::indices).
///
/// This unfortunately can't simply be an [`IndexRange<I>`], since its
/// exclusive end would be out of range for e.g. a full [`IdxEnum`](crate::IdxEnum).
/// Using [`IndexRangeInclusive`] instead would drag along its awkward `exclusive`
/// flag, a design we inherit from Rust std.
/// So we simply store `usize`s and convert on yield.
pub struct Indices<I> {
    start: usize,
    end: usize,
    _phantom: PhantomData<fn() -> I>,
}

impl<I> Indices<I> {
    /// Yields the indices `0..len`.
    pub fn new(len: usize) -> Self {
        Self {
            start: 0,
            end: len,
            _phantom: PhantomData,
        }
    }
}

impl<I> Clone for Indices<I> {
    fn clone(&self) -> Self {
        Self {
            start: self.start,
            end: self.end,
            _phantom: PhantomData,
        }
    }
}

impl<I> core::fmt::Debug for Indices<I> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("Indices")
            .field("start", &self.start)
            .field("end", &self.end)
            .finish()
    }
}

impl<I: Idx> Iterator for Indices<I> {
    type Item = I;
    #[inline]
    fn next(&mut self) -> Option<I> {
        if self.start >= self.end {
            return None;
        }
        let curr = self.start;
        self.start += 1;
        Some(I::from_usize(curr))
    }
    #[inline]
    fn nth(&mut self, n: usize) -> Option<I> {
        self.start = self.start.saturating_add(n).min(self.end);
        self.next()
    }
    #[inline]
    fn size_hint(&self) -> (usize, Option<usize>) {
        let len = self.end - self.start;
        (len, Some(len))
    }
}

impl<I: Idx> DoubleEndedIterator for Indices<I> {
    #[inline]
    fn next_back(&mut self) -> Option<I> {
        if self.start >= self.end {
            return None;
        }
        self.end -= 1;
        Some(I::from_usize(self.end))
    }
    #[inline]
    fn nth_back(&mut self, n: usize) -> Option<I> {
        self.end = self.end.saturating_sub(n).max(self.start);
        self.next_back()
    }
}

impl<I: Idx> ExactSizeIterator for Indices<I> {}
impl<I: Idx> core::iter::FusedIterator for Indices<I> {}

#[cfg(test)]
mod test {
    use super::{IndexRangeBounds, IndexRangeInclusive};

    #[test]
    #[allow(clippy::reversed_empty_ranges)]
    fn reversed_range_is_empty() {
        assert_eq!((3u32..1).index_range().count(), 0);
        assert_eq!((3u32..=1).index_range().count(), 0);
    }

    #[test]
    fn inclusive_canonicalize() {
        let r = IndexRangeInclusive {
            start: 2u32,
            end: 4,
            exclusive: false,
        };
        assert_eq!(r.canonicalize(10), 2..5);
    }
}
