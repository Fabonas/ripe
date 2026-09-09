use std::fmt::Display;

pub(crate) const LOW_STOCK_PIECES: i64 = 5;
pub(crate) const LOW_STOCK_VOLUME: i64 = 500;

#[derive(Debug)]
pub(crate) enum Unit {
  Gram,
  Milliliter,
  Piece(String),
}

impl Display for Unit {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    let unit_str = match self {
      Unit::Gram => "g",
      Unit::Milliliter => "mL",
      Unit::Piece(x) => x,
    };

    write!(f, "{}", unit_str)
  }
}

impl Unit {
  pub fn parse(input: &str, mut amount: i64) -> (i64, Unit) {
    let unit = match input.to_lowercase().as_str() {
      "kg" => {
        amount *= 1000;
        Unit::Gram
      }
      "g" => Unit::Gram,
      "l" => {
        amount *= 1000;
        Unit::Milliliter
      }
      "ml" => Unit::Milliliter,
      x => Unit::Piece(x.to_owned()),
    };

    (amount, unit)
  }
}

pub struct Capacity {
  pub(crate) amount: i64,
  pub(crate) unit: Unit,
}

impl Capacity {
  pub fn construct(amount: i64, unit_str: String) -> Self {
    let (amount, unit) = Unit::parse(unit_str.as_str(), amount);

    Self { amount, unit }
  }
}

pub struct Item {
  pub(crate) name: String,
  pub(crate) expiry: String,
  pub(crate) category: String,
  pub(crate) capacity: Capacity,
}

impl Item {
  pub fn new(name: String, expiry: String, capacity: Capacity, category: String) -> Self {
    Self {
      name,
      expiry,
      category,
      capacity,
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn rescales_kilograms_to_grams() {
    let (amount, unit) = Unit::parse("kg", 2);

    assert_eq!(amount, 2000);
    assert!(matches!(unit, Unit::Gram));
    assert_eq!(unit.to_string(), "g");
  }

  #[test]
  fn rescales_litres_to_millilitres() {
    let (amount, unit) = Unit::parse("l", 1);

    assert_eq!(amount, 1000);
    assert!(matches!(unit, Unit::Milliliter));
    assert_eq!(unit.to_string(), "mL");
  }

  #[test]
  fn keeps_grams_and_millilitres_unchanged() {
    let (amount, unit) = Unit::parse("g", 250);
    assert_eq!(amount, 250);
    assert!(matches!(unit, Unit::Gram));

    let (amount, unit) = Unit::parse("ml", 250);
    assert_eq!(amount, 250);
    assert!(matches!(unit, Unit::Milliliter));
  }

  #[test]
  fn accepts_uppercase_unit_names() {
    let (amount, unit) = Unit::parse("KG", 3);
    assert_eq!(amount, 3000);
    assert!(matches!(unit, Unit::Gram));

    let (amount, unit) = Unit::parse("L", 3);
    assert_eq!(amount, 3000);
    assert!(matches!(unit, Unit::Milliliter));

    let (amount, unit) = Unit::parse("ML", 5);
    assert_eq!(amount, 5);
    assert!(matches!(unit, Unit::Milliliter));
  }

  #[test]
  fn treats_an_unknown_unit_as_a_piece() {
    let (amount, unit) = Unit::parse("tray", 12);

    assert_eq!(amount, 12);
    assert!(matches!(unit, Unit::Piece(ref name) if name == "tray"));
    assert_eq!(unit.to_string(), "tray");
  }

  #[test]
  fn lowercases_a_custom_unit_name() {
    // `Bag` and `bag` become one unit, so `search` and the low-stock rule see one group.
    let (amount, unit) = Unit::parse("Bag", 5);

    assert_eq!(amount, 5);
    assert!(matches!(unit, Unit::Piece(ref name) if name == "bag"));
  }

  #[test]
  fn formats_each_unit() {
    assert_eq!(Unit::Gram.to_string(), "g");
    assert_eq!(Unit::Milliliter.to_string(), "mL");
    assert_eq!(Unit::Piece("bottle".to_string()).to_string(), "bottle");
  }
}
