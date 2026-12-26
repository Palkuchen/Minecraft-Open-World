//! Reads the places of this level from the environment. Without them nothing appears by itself.

use std::{env, str::FromStr};

pub fn is_true(name: &str) -> bool {
    env::var(name).is_ok_and(|value| value == "true")
}

/// Text that is missing or empty means the same.
pub fn text(name: &str) -> Option<String> {
    env::var(name).ok().filter(|value| !value.trim().is_empty())
}

pub fn numbers<const COUNT: usize>(name: &str) -> Result<Option<[i32; COUNT]>, String> {
    text(name)
        .map(|text| parse(&text).map_err(|error| format!("{name}: {error}")))
        .transpose()
}

pub fn parse<const COUNT: usize>(text: &str) -> Result<[i32; COUNT], String> {
    let numbers = text
        .split_whitespace()
        .map(i32::from_str)
        .collect::<Result<Vec<_>, _>>()
        .map_err(|error| format!("{text:?}: {error}"))?;
    numbers
        .try_into()
        .map_err(|_| format!("{text:?} should have {COUNT} numbers"))
}
