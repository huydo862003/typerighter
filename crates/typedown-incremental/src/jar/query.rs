use std::borrow::Cow;
use std::cell::UnsafeCell;
use std::hash::Hash;
use std::sync::atomic::{AtomicU32, Ordering};

use dashmap::DashMap;

use crate::dependency::DependencyId;
use crate::storage::Revision;

const COMPUTING: u32 = u32::MAX;

pub struct QueryJarEntry<V> {
  pub value: V,
  pub changed_at: Revision,
  pub dependencies: Box<[(DependencyId, Revision)]>,
}

struct Slot<K, V> {
  // Key is written once at allocation and never changes
  key: K,
  // Entry is written under COMPUTING and published via verified_at
  entry: UnsafeCell<Option<QueryJarEntry<V>>>,
  verified_at: AtomicU32,
}

pub struct QueryJar<K: Clone + Hash + PartialEq + Eq + 'static, V: Clone + PartialEq> {
  // Single vec ensures key/entry/verified_at for slot i are always aligned
  slots: boxcar::Vec<Slot<K, V>>,
  // Cow::Borrowed points into slot keys (stable addresses from boxcar)
  map: DashMap<Cow<'static, K>, u32>,
}

unsafe impl<K: Clone + Hash + PartialEq + Eq + 'static + Send, V: Clone + PartialEq + Send> Send
  for QueryJar<K, V>
{
}
unsafe impl<
  K: Clone + Hash + PartialEq + Eq + 'static + Send + Sync,
  V: Clone + PartialEq + Send + Sync,
> Sync for QueryJar<K, V>
{
}

impl<K: Clone + Hash + PartialEq + Eq + 'static, V: Clone + PartialEq> QueryJar<K, V> {
  pub fn new() -> Self {
    Self {
      slots: boxcar::Vec::new(),
      map: DashMap::new(),
    }
  }

  #[inline]
  pub fn lookup(
    &self,
    key: &K,
    current_revision: Revision,
    green_check_fn: &impl Fn(&DependencyId, Revision) -> bool,
  ) -> QueryJarEntryLookup<'_, K, V> {
    // Fast path: lock-free read of map + verified_at (Cow<K>: Borrow<K>)
    if let Some(tagged_index_ref) = self.map.get(key) {
      let tagged_index = *tagged_index_ref.value() as usize;
      drop(tagged_index_ref);

      if let Some(slot) = self.slots.get(tagged_index) {
        let verified_at = slot.verified_at.load(Ordering::Acquire); // (2a)

        // another thread is computing this slot
        if verified_at == COMPUTING {
          return QueryJarEntryLookup::Waiting(tagged_index as u32);
        }

        // already verified this revision
        // SAFETY: verified_at != COMPUTING (2a), so (1a) is visible at (2b)
        if Revision::from(verified_at) >= current_revision
          && let Some(entry) = unsafe { (*slot.entry.get()).as_ref() }
        // (2b)
        {
          return QueryJarEntryLookup::Computed(
            std::borrow::Cow::Borrowed(&entry.value),
            tagged_index as u32,
            entry.changed_at,
          );
        }
      }
    }

    // Slow path: allocate slot first to get a stable key reference for the Cow
    let slot_index = self.slots.push(Slot {
      key: key.clone(),
      entry: UnsafeCell::new(None),
      verified_at: AtomicU32::new(COMPUTING),
    });
    let slot_key_ref = &self.slots.get(slot_index).unwrap().key;
    // SAFETY: boxcar entries have stable addresses; slots outlive the map
    let cow_key = Cow::Borrowed(unsafe { &*(slot_key_ref as *const K) });

    match self.map.entry(cow_key) {
      // No existing entry, claim our pre-allocated slot
      dashmap::mapref::entry::Entry::Vacant(vacant) => {
        let index = slot_index as u32;
        vacant.insert(index);
        QueryJarEntryLookup::Claimed(ClaimedEntry {
          jar: self,
          index,
          previous_verified_at: None,
          completed: false,
        })
      }

      // Entry exists (another thread or prior revision), recheck under lock
      dashmap::mapref::entry::Entry::Occupied(occupied) => {
        let tagged_index = *occupied.get() as usize;
        // Release the entry lock before doing green check (which may recurse)
        drop(occupied);

        // Our pre-allocated slot is orphaned (not in map), harmless waste

        let Some(slot) = self.slots.get(tagged_index) else {
          return QueryJarEntryLookup::Waiting(tagged_index as u32);
        };

        let verified_at = slot.verified_at.load(Ordering::Acquire); // (2a)

        // another thread is computing this slot
        if verified_at == COMPUTING {
          return QueryJarEntryLookup::Waiting(tagged_index as u32);
        }

        // Verified since we last checked
        // SAFETY: verified_at != COMPUTING (2a), so (1a) is visible at (2b)
        if Revision::from(verified_at) >= current_revision
          && let Some(entry) = unsafe { (*slot.entry.get()).as_ref() }
        // (2b)
        {
          return QueryJarEntryLookup::Computed(
            std::borrow::Cow::Borrowed(&entry.value),
            tagged_index as u32,
            entry.changed_at,
          );
        }

        // Stale: snapshot deps + value then drop the UnsafeCell ref
        // Green check may take time, another thread could CAS + write meanwhile
        // SAFETY: verified_at != COMPUTING (2a), so (1a) is visible at (2b)
        let snapshot = unsafe { (*slot.entry.get()).as_ref() } // (2b)
          .map(|entry| {
            (
              entry.value.clone(),
              entry.changed_at,
              entry.dependencies.clone(),
            )
          });

        if let Some((value, changed_at, dependencies)) = snapshot {
          let all_green = dependencies
            .iter()
            .all(|(dep, dep_changed_at)| green_check_fn(dep, *dep_changed_at));

          if all_green {
            // Backdate: CAS instead of plain store to avoid overwriting COMPUTING set by another thread
            if slot
              .verified_at
              .compare_exchange(
                verified_at,
                current_revision.as_u32(),
                Ordering::Release,
                Ordering::Relaxed,
              )
              .is_ok()
            {
              return QueryJarEntryLookup::Computed(
                std::borrow::Cow::Owned(value),
                tagged_index as u32,
                changed_at,
              );
            }
            // Another thread claimed the slot, fall through to CAS below
          }
        }

        // Deps are red, CAS verified_at to COMPUTING to claim exclusive recompute
        // Only one thread wins the CAS, losers wait
        if slot
          .verified_at
          .compare_exchange(verified_at, COMPUTING, Ordering::AcqRel, Ordering::Relaxed)
          .is_ok()
        {
          QueryJarEntryLookup::Claimed(ClaimedEntry {
            jar: self,
            index: tagged_index as u32,
            previous_verified_at: Some(verified_at),
            completed: false,
          })
        } else {
          QueryJarEntryLookup::Waiting(tagged_index as u32)
        }
      }
    }
  }

  #[inline]
  pub fn get_key(&self, index: usize) -> Option<&K> {
    self.slots.get(index).map(|slot| &slot.key)
  }

  #[inline]
  pub fn prune(&mut self) {
    self.slots = boxcar::Vec::new();
    self.map.clear();
  }
}

impl<K: Clone + Hash + PartialEq + Eq + 'static, V: Clone + PartialEq> Default for QueryJar<K, V> {
  fn default() -> Self {
    Self::new()
  }
}

pub enum QueryJarEntryLookup<'a, K: Clone + Hash + PartialEq + Eq + 'static, V: Clone + PartialEq> {
  /// Cow::Borrowed on cache hit (no clone), Cow::Owned on green-check snapshot
  Computed(std::borrow::Cow<'a, V>, u32, Revision),
  Claimed(ClaimedEntry<'a, K, V>),
  /// entry_index of the slot being computed by another thread
  Waiting(u32),
}

pub struct ClaimedEntry<'a, K: Clone + Hash + PartialEq + Eq + 'static, V: Clone + PartialEq> {
  jar: &'a QueryJar<K, V>,
  index: u32,
  // verified_at before CAS, None for newly allocated slots
  previous_verified_at: Option<u32>,
  completed: bool,
}

impl<K: Clone + Hash + PartialEq + Eq + 'static, V: Clone + PartialEq> ClaimedEntry<'_, K, V> {
  #[inline]
  pub fn entry_index(&self) -> u32 {
    self.index
  }

  #[inline]
  pub fn complete(
    mut self,
    value: V,
    dependencies: Box<[(DependencyId, Revision)]>,
    current_revision: Revision,
  ) -> Revision {
    let index = self.index as usize;
    let slot = self
      .jar
      .slots
      .get(index)
      .expect("claimed index out of bounds");

    // SAFETY:
    // - verified_at == COMPUTING (sole writer via CAS in lookup or new allocation)
    // - Readers:
    //   1a. New slot: verified_at is COMPUTING from allocation, so no reader can get past (2a) before (1b)
    //   1b. Stale slot: on seeing old_verified_at, threads race to CAS it to COMPUTING; only the winner proceeds to (1a), so there is no concurrent reader when the writer is at (1a)
    //   2. If the writer has gotten past (1b), the Acquire in (2a) synchronizes with the (1b) Release, so (1a) is visible at (2b)
    let changed_at = unsafe {
      // Backdate: keep old changed_at if value unchanged
      let old_changed_at = (*slot.entry.get()).as_ref().and_then(|old| {
        if old.value == value {
          Some(old.changed_at)
        } else {
          None
        }
      });
      let changed_at = old_changed_at.unwrap_or(current_revision);
      *slot.entry.get() = Some(QueryJarEntry {
        value,
        changed_at,
        dependencies,
      }); // (1a)
      changed_at
    };

    // Publish: Release pairs with Acquire in lookup
    slot
      .verified_at
      .store(current_revision.as_u32(), Ordering::Release); // (1b)
    self.completed = true;
    changed_at
  }
}

impl<K: Clone + Hash + PartialEq + Eq + 'static, V: Clone + PartialEq> Drop
  for ClaimedEntry<'_, K, V>
{
  fn drop(&mut self) {
    if self.completed {
      return;
    }
    let index = self.index as usize;
    let Some(slot) = self.jar.slots.get(index) else {
      return;
    };
    match self.previous_verified_at {
      // CAS path: restore old verified_at so readers with in-flight loads stay valid
      Some(old_verified_at) => slot.verified_at.store(old_verified_at, Ordering::Release),
      // New alloc path: remove from map so next lookup re-allocates
      None => {
        self.jar.map.remove(&slot.key as &K);
      }
    }
  }
}
