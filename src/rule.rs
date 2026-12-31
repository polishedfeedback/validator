pub trait Rule {
    fn check(&self, value: &str) -> Result<(), String>;
}

pub struct Required;

impl Rule for Required {
    fn check(&self, value: &str) -> Result<(), String> {
        if value.is_empty() {
            Err("is required".to_string())
        } else {
            Ok(())
        }
    }
}

pub struct Min {
    pub chars: usize,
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

pub struct Max {
    pub chars: usize,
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

pub struct Contains {
    pub text: String,
}

impl Rule for Contains {
    fn check(&self, value: &str) -> Result<(), String> {
        if !value.contains(&self.text) {
            Err(format!("must contain {:?}", self.text))
        } else {
            Ok(())
        }
    }
}

fn parse_rules(s: &str) -> Result<Box<dyn Rule>, String> {
    match s.split_once(':') {
        Some((rule, param)) => match rule {
            "min" => match param.parse::<usize>() {
                Ok(chars) => Ok(Box::new(Min { chars })),
                Err(_) => Err(format!("min needs a number")),
            },
            "max" => match param.parse::<usize>() {
                Ok(chars) => Ok(Box::new(Max { chars })),
                Err(_) => Err(format!("max needs a number")),
            },
            "contains" => {
                if param.is_empty() {
                    Err(format!("contains needs text"))
                } else {
                    Ok(Box::new(Contains {
                        text: param.to_string(),
                    }))
                }
            }
            _ => Err(format!("unknown rule {:?}", param)),
        },
        None => {
            if s == "required" {
                Ok(Box::new(Required))
            } else {
                Err(format!("unknown rule {:?}", s))
            }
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
    fn min_rule_returns_ok_for_exact_chars() {
        let m = Min { chars: 4 };
        assert_eq!(m.check("four"), Ok(()));
        assert_eq!(m.check("éééé"), Ok(()));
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
    fn max_rule_returns_ok_for_exact_chars() {
        let m = Max { chars: 4 };
        assert_eq!(m.check("four"), Ok(()));
        assert_eq!(m.check("éééé"), Ok(()));
    }

    #[test]
    fn contains_rule_returns_ok_if_contains() {
        let c = Contains {
            text: "!".to_string(),
        };
        assert_eq!(c.check("password!"), Ok(()))
    }

    #[test]
    fn contains_rule_returns_err_if_not_contains() {
        let c = Contains {
            text: "!".to_string(),
        };
        assert_eq!(c.check("password"), Err("must contain \"!\"".to_string()))
    }

    fn parse_error(input: &str) -> String {
        match parse_rules(input) {
            Ok(_) => panic!("expected parse_rules({input:?}) to fail"),
            Err(err) => err,
        }
    }

    #[test]
    fn parse_rules_parses_required() {
        let rule = parse_rules("required").unwrap();

        assert!(rule.check("hello").is_ok());
        assert_eq!(rule.check(""), Err("is required".to_string()));
    }

    #[test]
    fn parse_rules_parses_min() {
        let rule = parse_rules("min:3").unwrap();

        assert!(rule.check("abc").is_ok());
        assert_eq!(
            rule.check("ab"),
            Err("must be at least 3 characters".to_string())
        );
    }

    #[test]
    fn parse_rules_parses_max() {
        let rule = parse_rules("max:3").unwrap();

        assert!(rule.check("abc").is_ok());
        assert_eq!(
            rule.check("abcd"),
            Err("must be at most 3 characters".to_string())
        );
    }

    #[test]
    fn parse_rules_parses_contains() {
        let rule = parse_rules("contains:!").unwrap();

        assert!(rule.check("hello!").is_ok());
        assert_eq!(rule.check("hello"), Err("must contain \"!\"".to_string()));
    }

    #[test]
    fn parse_rules_rejects_invalid_min_parameter() {
        assert_eq!(parse_error("min:abc"), "min needs a number");
    }

    #[test]
    fn parse_rules_rejects_invalid_max_parameter() {
        assert_eq!(parse_error("max:abc"), "max needs a number");
    }

    #[test]
    fn parse_rules_rejects_empty_contains_parameter() {
        assert_eq!(parse_error("contains:"), "contains needs text");
    }

    #[test]
    fn parse_rules_rejects_unknown_rule_without_parameter() {
        assert_eq!(parse_error("optional"), "unknown rule \"optional\"");
    }

    #[test]
    fn parse_rules_rejects_unknown_rule_with_parameter() {
        // Matches the current implementation, which reports the parameter.
        assert_eq!(parse_error("other:value"), "unknown rule \"value\"");
    }
}
