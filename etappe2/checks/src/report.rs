use std::fmt::Display;

/// Prints every result at once, so that a run can be followed.
#[derive(Default)]
pub struct Report {
    passed: usize,
    failed: usize,
}

impl Report {
    pub fn check(&mut self, what: &str, is_ok: bool, details: impl Display) {
        let result = if is_ok { "ok  " } else { "FAIL" };
        println!("{result} {what}: {details}");
        if is_ok {
            self.passed += 1;
        } else {
            self.failed += 1;
        }
    }

    pub fn note(&self, what: &str, details: impl Display) {
        println!("     {what}: {details}");
    }

    pub fn finish(&self) -> bool {
        println!("{} passed, {} failed", self.passed, self.failed);
        self.failed == 0 && self.passed > 0
    }
}
