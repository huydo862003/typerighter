use std::{hash::Hash, marker::PhantomData};

pub struct Jar<V: Clone + Hash + PartialEq + Eq>(PhantomData<V>);
