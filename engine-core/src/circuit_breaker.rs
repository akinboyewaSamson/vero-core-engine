use soroban_sdk::{Env, Address};

pub fn trip(env: Env, _guardian: Address) {
    env.events().publish(("CB", "tripped"), true);
}

pub fn reset(env: Env, _guardian: Address) {
    env.events().publish(("CB", "reset"), true);
}
