/** A normal enemy of the combat plugin, as its file in etappe3/enemies describes it. */
#[derive(Clone, Copy)]
pub struct Foe {
    pub name: &'static str,
    /** Name of the file. */
    pub key: &'static str,
    pub body: &'static str,
}

pub const SILT_RUNNER: Foe = Foe {
    name: "Schlickläufer",
    key: "schlicklaeufer",
    body: "husk",
};
pub const OIL_THROWER: Foe = Foe {
    name: "Tranwerfer",
    key: "tranwerfer",
    body: "witch",
};
pub const BOLLARD_HAND: Foe = Foe {
    name: "Pollerknecht",
    key: "pollerknecht",
    body: "iron_golem",
};
pub const TEST_BOSS: Foe = Foe {
    name: "Testboss",
    key: "testboss",
    body: "ravager",
};
