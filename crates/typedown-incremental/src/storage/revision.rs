/// Monotonically increasing revision counter
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(transparent)]
pub struct Revision(u32);

impl Revision {
  pub const ZERO: Self = Self(0);

  pub fn next(self) -> Self {
    Self(self.0 + 1)
  }

  pub fn as_u32(self) -> u32 {
    self.0
  }
}

impl From<u32> for Revision {
  fn from(value: u32) -> Self {
    Self(value)
  }
}
