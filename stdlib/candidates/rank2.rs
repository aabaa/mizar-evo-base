//! Candidate representation of subsets of {∅, {∅}}. No runtime registration.
pub(super) const TAG: &str = "pure-set-rank2-mask-v1";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum DecodeError {
    MissingTag,
    WrongTag,
    InvalidMask,
}

/// The two possible members determine the set extensionally.
/// Private fields keep input validation at the tagged boundary.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Rank2 {
    has_empty: bool,
    has_singleton_empty: bool,
}

impl Rank2 {
    /// Check the original signed payload before inspecting either bit.
    pub(super) fn decode(tag: Option<&str>, mask: i128) -> Result<Self, DecodeError> {
        if tag.ok_or(DecodeError::MissingTag)? != TAG {
            return Err(DecodeError::WrongTag);
        }
        if !(0..=3).contains(&mask) {
            return Err(DecodeError::InvalidMask);
        }
        Ok(Self {
            has_empty: mask & 1 != 0,
            has_singleton_empty: mask & 2 != 0,
        })
    }

    /// An element of rank exactly two cannot belong to any set in this domain.
    pub(super) fn contains(self, element: Self) -> bool {
        match (element.has_empty, element.has_singleton_empty) {
            (false, false) => self.has_empty,
            (true, false) => self.has_singleton_empty,
            (_, true) => false,
        }
    }
}
