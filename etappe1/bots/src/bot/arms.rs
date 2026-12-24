use std::time::Duration;

/** What a player knows about a weapon after a few minutes. */
#[derive(Clone, Copy, Debug)]
pub struct Arms {
    pub name: &'static str,
    /** Where `/probe waffen` puts it. */
    pub slot: u8,
    /** A little slower than the weapon, because the ping varies. */
    pub rhythm: Duration,
    pub reach: f64,
    pub combo: &'static [f64],
}

pub const KEEL_BLADE: Arms = Arms {
    name: "Kielklinge",
    slot: 0,
    rhythm: Duration::from_millis(650),
    reach: 3.0,
    combo: &[5.0, 6.0, 10.0],
};

pub const NET_KNIFE: Arms = Arms {
    name: "Netzmesser",
    slot: 1,
    rhythm: Duration::from_millis(400),
    reach: 2.5,
    combo: &[3.0, 3.0, 4.0, 4.0, 8.0],
};

pub const ANCHOR_AXE: Arms = Arms {
    name: "Ankerbeil",
    slot: 2,
    rhythm: Duration::from_millis(1250),
    reach: 4.0,
    combo: &[10.0, 16.0],
};
