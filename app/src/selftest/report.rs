use serde_json::Value;

const EXIT_PASSED: i32 = 0;
const EXIT_FAILED: i32 = 1;

#[derive(Default)]
pub struct Report {
    failed: usize,
}

impl Report {
    pub fn record(&mut self, name: &str, result: Result<(), String>) {
        match result {
            Ok(()) => println!("PASS {name}"),
            Err(detail) => {
                self.failed += 1;
                println!("FAIL {name}: {detail}");
            }
        }
    }

    pub fn exit_code(&self) -> i32 {
        if self.failed == 0 {
            EXIT_PASSED
        } else {
            EXIT_FAILED
        }
    }
}

pub fn expect_value(actual: Result<Value, String>, expected: Value) -> Result<(), String> {
    match actual {
        Ok(value) if value == expected => Ok(()),
        Ok(value) => Err(format!("expected {expected}, got {value}")),
        Err(error) => Err(format!("expected {expected}, got error {error}")),
    }
}
