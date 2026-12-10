use std::sync::atomic::{AtomicU16, Ordering};

pub struct QueryStorage {
  id: u16,
}

impl QueryStorage {
  pub fn new() -> Self {
    static NEXT_ID: AtomicU16 = AtomicU16::new(0);
    Self {
      id: NEXT_ID.fetch_add(1, Ordering::Relaxed),
    }
  }

  pub fn id(&self) -> u16 {
    self.id
  }
}
