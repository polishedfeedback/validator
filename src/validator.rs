use crate::rule::Rule;
struct Validator {
    rules: Vec<Box<dyn Rule>>,
}

impl Validator {
    fn new() -> Self {
        Validator { rules: vec![] }
    }

    fn add(&mut self, rule: Box<dyn Rule>) {
        self.rules.push(rule)
    }

    fn validate<'a>(&self, value: &'a str) -> Result<&'a str, Vec<String>> {
        let mut errs = vec![];
        for rule in &self.rules {
            match rule.check(value) {
                Err(e) => errs.push(e),
                Ok(()) => {}
            }
        }
        if !errs.is_empty() {
            Err(errs)
        } else {
            Ok(value)
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::rule::{Contains, Max, Min, Required};

    use super::*;

    #[test]
    fn validator_should_fail_for_rules_not_met() {
        let mut v = Validator::new();
        v.add(Box::new(Required));
        v.add(Box::new(Min { chars: 4 }));
        v.add(Box::new(Max { chars: 20 }));
        v.add(Box::new(Contains {
            text: "!".to_string(),
        }));
        assert_eq!(
            v.validate(""),
            Err(vec![
                String::from("is required"),
                String::from("must be at least 4 characters"),
                String::from("must contain \"!\"")
            ])
        )
    }

    #[test]
    fn validator_should_pass_for_rules_met() {
        let mut v = Validator::new();
        v.add(Box::new(Required));
        v.add(Box::new(Min { chars: 4 }));
        v.add(Box::new(Max { chars: 20 }));
        v.add(Box::new(Contains {
            text: "!".to_string(),
        }));
        assert_eq!(v.validate("password!"), Ok("password!"))
    }

    #[test]
    fn proof_test_for_value_outlives_validator() {
        let value = "password!";
        let res;
        {
            let mut v = Validator::new();
            v.add(Box::new(Required));
            v.add(Box::new(Min { chars: 4 }));
            res = v.validate(value);
        }
        assert_eq!(res, Ok("password!"));
    }
}
