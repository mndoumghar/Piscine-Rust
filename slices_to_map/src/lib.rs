use std::collections::HashMap;
use std::hash::Hash;
pub fn slices_to_map<'a, T: Hash + Eq ,U>(k: &'a [T],v:  &'a [U]) -> HashMap<&'a T, &'a U> {
    k.into_iter().zip(v).collect()
}