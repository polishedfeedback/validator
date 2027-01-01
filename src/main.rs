mod rule;
mod validator;

use crate::validator::Validator;

fn main() {
    match Validator::from_rules("required|min:8|contains:!") {
        Ok(validator) => {
            for value in ["hunter2", "correcthorse!", ""] {
                match validator.validate(value) {
                    Ok(valid) => println!("OK: {:?}", valid),
                    Err(errors) => println!("Errors: {:?}", errors),
                }
            }
        }
        Err(error) => println!("Error: {}", error),
    }

    match Validator::from_rules("max:abc") {
        Ok(_) => {}
        Err(error) => println!("Error: {}", error),
    }
}
