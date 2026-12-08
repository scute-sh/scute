//! A stack that shares what's below its top: pushing returns a new stack and leaves the old one
//! as it was, so stacks pushed from the same one share everything under their tops.

use std::sync::Arc;

pub struct Stack<T>(Option<Arc<Link<T>>>);

struct Link<T> {
    top: T,
    below: Option<Arc<Link<T>>>,
    len: usize,
}

impl<T> Stack<T> {
    pub fn new() -> Self {
        Self(None)
    }

    /// This stack with `top` on top of it.
    pub fn push(&self, top: T) -> Self {
        Self(Some(Arc::new(Link {
            top,
            below: self.0.clone(),
            len: self.len() + 1,
        })))
    }

    pub fn len(&self) -> usize {
        self.0.as_ref().map_or(0, |link| link.len)
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_none()
    }

    /// Every item, from the top down.
    pub fn iter(&self) -> impl Iterator<Item = &T> {
        std::iter::successors(self.0.as_deref(), |link| link.below.as_deref()).map(|link| &link.top)
    }
}

impl<T> Default for Stack<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> Clone for Stack<T> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}

/// Unlinks the items below one by one, so dropping a deep stack takes no deep recursion.
impl<T> Drop for Link<T> {
    fn drop(&mut self) {
        let mut below = self.below.take();
        while let Some(link) = below {
            below = match Arc::try_unwrap(link) {
                Ok(mut link) => link.below.take(),
                Err(_) => None,
            };
        }
    }
}
