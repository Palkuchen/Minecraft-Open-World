#[derive(Clone, Copy, Debug)]
pub struct TickTimes {
    pub p50: f64,
    pub p95: f64,
    pub p99: f64,
}

impl TickTimes {
    /** Parses the percentile line that `/tick query` prints. */
    pub fn parse(line: &str) -> Option<Self> {
        Some(Self {
            p50: value_after(line, "P50:")?,
            p95: value_after(line, "P95:")?,
            p99: value_after(line, "P99:")?,
        })
    }
}

/** Reads the average that `tps` prints, in milliseconds. */
pub fn parse_mean_tick(line: &str) -> Option<f64> {
    let (_, rest) = line.split_once("MSPT: ")?;
    rest.split_once("ms")?.0.parse().ok()
}

fn value_after(line: &str, label: &str) -> Option<f64> {
    let (_, rest) = line.split_once(label)?;
    let number: String = rest
        .trim_start()
        .chars()
        .take_while(|c| c.is_ascii_digit() || *c == '.')
        .collect();
    number.parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_percentiles() {
        let line = "Percentiles: P50: 1.25ms P95: 3.50ms P99: 9.75ms. Sample: 100";
        let times = TickTimes::parse(line).unwrap();
        assert_eq!((times.p50, times.p95, times.p99), (1.25, 3.5, 9.75));
    }

    #[test]
    fn ignores_other_lines() {
        assert!(TickTimes::parse("The game is running normally").is_none());
    }
}
