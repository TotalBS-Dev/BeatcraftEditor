use parking_lot::{RwLock, RwLockReadGuard};
use std::cell::UnsafeCell;
use std::mem::{self, ManuallyDrop, MaybeUninit};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

mod private {
    use super::*;

    pub trait Sealed {}

    pub trait Storage<T> {
        type Output;
        fn with_capacity(capacity: usize) -> Self;
        fn get(&self, idx: usize) -> Option<&T>;
        fn finalize(&mut self, length: usize) -> Self::Output;
        fn cleanup(&mut self, length: usize);
    }

    type Slots<T> = Vec<UnsafeCell<MaybeUninit<T>>>;

    fn uninit_slots<T>(n: usize) -> Slots<T> {
        let mut slots = Vec::new();
        slots.resize_with(n, || UnsafeCell::new(MaybeUninit::uninit()));
        slots
    }

    /// # Safety
    /// The first `length` slots must be initialized.
    unsafe fn into_vec<T>(slots: Slots<T>, length: usize) -> Vec<T> {
        let mut slots = ManuallyDrop::new(slots);
        // SAFETY: both wrappers are repr(transparent), caller guarantees init
        unsafe {
            Vec::from_raw_parts(slots.as_mut_ptr().cast::<T>(), length, slots.capacity())
        }
    }

    pub struct SlotVecInner<T> {
        pub data: Slots<T>,
        pub claimed: Vec<AtomicBool>,
        pub ready: Vec<AtomicBool>,
    }

    impl<T> Storage<T> for SlotVecInner<T> {
        type Output = Option<Vec<T>>;

        fn with_capacity(capacity: usize) -> Self {
            let mut claimed = Vec::new();
            claimed.resize_with(capacity, Default::default);
            let mut ready = Vec::new();
            ready.resize_with(capacity, Default::default);
            Self { data: uninit_slots(capacity), claimed, ready }
        }

        fn get(&self, idx: usize) -> Option<&T> {
            if !self.ready.get(idx)?.load(Ordering::Acquire) {
                return None;
            }
            // SAFETY: ready is only set after the write, and values are never overwritten
            Some(unsafe { (*self.data[idx].get()).assume_init_ref() })
        }

        fn finalize(&mut self, length: usize) -> Self::Output {
            if !self.claimed[..length].iter_mut().all(|f| *f.get_mut()) {
                return None; // cleanup drops the values
            }
            self.claimed.clear();
            // SAFETY: every slot in 0..length was claimed and written
            Some(unsafe { into_vec(mem::take(&mut self.data), length) })
        }

        fn cleanup(&mut self, _length: usize) {
            for (slot, flag) in self.data.iter_mut().zip(&mut self.claimed) {
                if *flag.get_mut() {
                    // SAFETY: claimed slots have initialized values
                    unsafe { slot.get_mut().assume_init_drop() };
                }
            }
        }
    }

    pub struct PushVecInner<T> {
        pub data: Slots<T>,
        pub ready: Vec<AtomicBool>,
    }

    impl<T> Storage<T> for PushVecInner<T> {
        type Output = Vec<T>;

        fn with_capacity(capacity: usize) -> Self {
            let mut ready = Vec::new();
            ready.resize_with(capacity, Default::default);
            Self {
                data: uninit_slots(capacity),
                ready,
            }
        }

        fn get(&self, idx: usize) -> Option<&T> {
            if !self.ready.get(idx)?.load(Ordering::Acquire) {
                return None;
            }
            // SAFETY: ready is only set after the write, and values are never overwritten
            Some(unsafe { (*self.data[idx].get()).assume_init_ref() })
        }

        fn finalize(&mut self, length: usize) -> Self::Output {
            // SAFETY: every index below length was reserved and written
            unsafe { into_vec(mem::take(&mut self.data), length) }
        }

        fn cleanup(&mut self, length: usize) {
            // take() rather than slicing: data is empty after finalize
            for slot in self.data.iter_mut().take(length) {
                // SAFETY: 0..length has initialized values
                unsafe { slot.get_mut().assume_init_drop() };
            }
        }
    }
}

use private::{PushVecInner, Sealed, SlotVecInner, Storage};

pub trait ThreadVecMode<T>: Sealed {
    type Output;
    type Backing: Storage<T, Output = Self::Output>;
}

pub struct SlotVec;
impl Sealed for SlotVec {}
impl<T> ThreadVecMode<T> for SlotVec {
    type Output = Option<Vec<T>>;
    type Backing = SlotVecInner<T>;
}

pub struct PushVec;
impl Sealed for PushVec {}
impl<T> ThreadVecMode<T> for PushVec {
    type Output = Vec<T>;
    type Backing = PushVecInner<T>;
}

/// A type of Vec that can be safely written to from multiple threads
/// and then turned into a normal Vec<T> at the end.
pub struct ThreadVec<T, M: ThreadVecMode<T>> {
    inner: RwLock<M::Backing>,
    length: AtomicUsize,
}

// SAFETY: through &self, values are only moved in, and each slot has one writer.
unsafe impl<T: Send> Sync for ThreadVec<T, SlotVec> {}
unsafe impl<T: Send> Sync for ThreadVec<T, PushVec> {}

impl<T, M: ThreadVecMode<T>> ThreadVec<T, M> {
    pub fn new() -> Self {
        Self::with_capacity(0)
    }

    pub fn with_capacity(capacity: usize) -> Self {
        Self {
            inner: RwLock::new(M::Backing::with_capacity(capacity)),
            length: AtomicUsize::new(0),
        }
    }

    pub fn finalize(mut self) -> M::Output {
        let length = *self.length.get_mut();
        self.inner.get_mut().finalize(length)
    }

    /// Returns an iterator over whatever elements happen to be ready.
    /// This does not guarantee that these elements can't change during
    /// iteration, However if the backing vector reaches max capacity,
    /// values won't be able to insert into the ThreadVec until this
    /// view is dropped.
    pub fn view(&self) -> View<'_, T, M>
    where
        T: Sync
    {
        let inner = self.inner.read();
        let end = self.length.load(Ordering::Relaxed);
        View { inner, end }
    }

}

impl<T, M: ThreadVecMode<T>> Default for ThreadVec<T, M> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> ThreadVec<T, SlotVec> {
    pub fn set(&self, idx: usize, value: T) -> Result<(), T> {
        loop {
            {
                let inner = self.inner.read();
                if let Some(flag) = inner.claimed.get(idx) {
                    if flag.swap(true, Ordering::Relaxed) {
                        return Err(value);
                    }
                    // SAFETY: swap gave exclusive access
                    unsafe { (*inner.data[idx].get()).write(value) };
                    inner.ready[idx].store(true, Ordering::Release);
                    self.length.fetch_max(idx + 1, Ordering::Relaxed);
                    return Ok(());
                }
            }
            let mut inner = self.inner.write();
            if idx >= inner.claimed.len() {
                let n = (idx + 1).next_power_of_two();
                inner.data.resize_with(n, || UnsafeCell::new(MaybeUninit::uninit()));
                inner.claimed.resize_with(n, Default::default);
                inner.ready.resize_with(n, Default::default);
            }
        }
    }
}

impl<T> ThreadVec<T, PushVec> {
    pub fn insert_next(&self, value: T) -> usize {
        loop {
            let cap = {
                let inner = self.inner.read();
                let reserved = self.length.try_update(
                    Ordering::Relaxed,
                    Ordering::Relaxed,
                    |n| (n < inner.data.len()).then_some(n + 1),
                );
                if let Ok(idx) = reserved {
                    // SAFETY: only this call gets this index
                    unsafe { (*inner.data[idx].get()).write(value) };
                    inner.ready[idx].store(true, Ordering::Release);
                    return idx;
                }
                inner.data.len()
            };

            let mut inner = self.inner.write();
            if inner.data.len() == cap {
                let new_cap = (cap * 2).max(4);
                inner.data.resize_with(new_cap, || UnsafeCell::new(MaybeUninit::uninit()));
                inner.ready.resize_with(new_cap, Default::default);
            }
        }
    }
}

impl<T, M: ThreadVecMode<T>> Drop for ThreadVec<T, M> {
    fn drop(&mut self) {
        let length = *self.length.get_mut();
        self.inner.get_mut().cleanup(length);
    }
}

pub struct View<'a, T, M: ThreadVecMode<T>> {
    inner: RwLockReadGuard<'a, M::Backing>,
    end: usize,
}

impl<'a, T, M: ThreadVecMode<T>> View<'a, T, M> {
    pub fn iter(&self) -> impl Iterator<Item = &T> + '_ {
        (0..self.end).filter_map(move |i| {
            (*self.inner).get(i)
        })
    }
}


#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;
    use std::thread;

    const THREADS: usize = 8;
    const PER_THREAD: usize = 10_000;

    /// Counts how many times values are dropped.
    struct Counted(Arc<AtomicUsize>);
    impl Drop for Counted {
        fn drop(&mut self) {
            self.0.fetch_add(1, Ordering::SeqCst);
        }
    }

    #[test]
    fn slot_interleaved_writes_with_growth() {
        let v = ThreadVec::<String, SlotVec>::new();
        thread::scope(|s| {
            for t in 0..THREADS {
                let v = &v;
                s.spawn(move || {
                    for i in 0..PER_THREAD {
                        let idx = t + THREADS * i;
                        assert!(v.set(idx, idx.to_string()).is_ok());
                    }
                });
            }
        });
        let out = v.finalize().expect("no gaps");
        let expected: Vec<String> = (0..THREADS * PER_THREAD).map(|i| i.to_string()).collect();
        assert_eq!(out, expected);
    }

    #[test]
    fn slot_only_one_writer_wins() {
        let v = ThreadVec::<usize, SlotVec>::with_capacity(1);
        let wins = AtomicUsize::new(0);
        thread::scope(|s| {
            for t in 0..THREADS {
                let (v, wins) = (&v, &wins);
                s.spawn(move || {
                    if v.set(0, t).is_ok() {
                        wins.fetch_add(1, Ordering::SeqCst);
                    }
                });
            }
        });
        assert_eq!(wins.load(Ordering::SeqCst), 1);
        assert_eq!(v.finalize().unwrap().len(), 1);
    }

    #[test]
    fn slot_gap_returns_none_and_drops_values() {
        let drops = Arc::new(AtomicUsize::new(0));
        let v = ThreadVec::<Counted, SlotVec>::new();
        assert!(v.set(0, Counted(drops.clone())).is_ok());
        assert!(v.set(5, Counted(drops.clone())).is_ok());
        assert!(v.finalize().is_none());
        assert_eq!(drops.load(Ordering::SeqCst), 2);
    }

    #[test]
    fn push_keeps_every_value() {
        let v = ThreadVec::<String, PushVec>::new();
        thread::scope(|s| {
            for t in 0..THREADS {
                let v = &v;
                s.spawn(move || {
                    for i in 0..PER_THREAD {
                        v.insert_next((t * PER_THREAD + i).to_string());
                    }
                });
            }
        });
        let mut out: Vec<usize> = v.finalize().iter().map(|x| x.parse().unwrap()).collect();
        out.sort_unstable();
        assert_eq!(out, (0..THREADS * PER_THREAD).collect::<Vec<_>>());
    }

    #[test]
    fn push_drops_each_value_once() {
        for finish in [false, true] {
            let drops = Arc::new(AtomicUsize::new(0));
            let v = ThreadVec::<Counted, PushVec>::with_capacity(2);
            for _ in 0..10 {
                v.insert_next(Counted(drops.clone()));
            }
            if finish {
                let out = v.finalize();
                assert_eq!(drops.load(Ordering::SeqCst), 0);
                drop(out);
            } else {
                drop(v);
            }
            assert_eq!(drops.load(Ordering::SeqCst), 10);
        }
    }
}
