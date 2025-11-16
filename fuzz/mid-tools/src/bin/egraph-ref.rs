use fuzz_mid_tools::egraph::{Input, SlowGraph};

fn main() {
    afl::fuzz!(|data: Input| data.run_reference::<SlowGraph>());
}
