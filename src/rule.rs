trait Rule {
    fn check(&self, value: &str) -> Result<(), String>;
}

struct Required;

impl Rule for Required {
    fn check(&self, value: &str) -> Result<(), String> {
        if value.is_empty() {
            Err("is required".to_string())
        } else {
            Ok(())
        }
    }
}

struct Min {
    chars: usize,
}

impl Rule for Min {
    fn check(&self, value: &str) -> Result<(), String> {
        if value.chars().count() < self.chars {
            Err(format!("must be at least {} characters", self.chars))
        } else {
            Ok(())
        }
    }
}

struct Max {
    chars: usize,
}

impl Rule for Max {
    fn check(&self, value: &str) -> Result<(), String> {
        if value.chars().count() > self.chars {
            Err(format!("must be at most {} characters", self.chars))
        } else {
            Ok(())
        }
    }
}

struct Contains {
    text: String,
}

impl Rule for Contains {
    fn check(&self, value: &str) -> Result<(), String> {
        if !self.text.contains(value) {
            Err(format!("must contain {value:?}"))
        } else {
            Ok(())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn required_rule_returns_ok_for_valid_value() {
        let r = Required;
        assert_eq!(r.check("valid"), Ok(()));
    }

    #[test]
    fn required_rule_returns_err_for_invalid_value() {
        let r = Required;
        assert_eq!(r.check(""), Err("is required".to_string()))
    }

    #[test]
    fn min_rule_returns_ok_for_valid_chars() {
        let m = Min { chars: 8 };
        assert_eq!(m.check("morethaneight"), Ok(()))
    }

    #[test]
    fn min_rule_returns_err_for_invalid_chars() {
        let m = Min { chars: 8 };
        assert_eq!(
            m.check("not8"),
            Err("must be at least 8 characters".to_string())
        )
    }

    #[test]
    fn max_rule_returns_ok_for_valid_chars() {
        let m = Max { chars: 10 };
        assert_eq!(m.check("lessthan8"), Ok(()))
    }

    #[test]
    fn max_rule_returns_err_for_invalid_chars() {
        let m = Max { chars: 10 };
        assert_eq!(
            m.check("morethanten"),
            Err("must be at most 10 characters".to_string())
        )
    }

    #[test]
    fn contains_rule_returns_ok_if_contains() {
        let c = Contains {
            text: "password!".to_string(),
        };
        assert_eq!(c.check("!"), Ok(()))
    }

    #[test]
    fn contains_rule_returns_err_if_not_contains() {
        let c = Contains {
            text: "password".to_string(),
        };
        assert_eq!(c.check("!"), Err("must contain \"!\"".to_string()))
    }
}
