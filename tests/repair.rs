use ternary_agent::*;

#[test]
fn recall_and_commit_use_the_newest_value() {
    // Slow model: a key has one long-term value and a list of recent ones.
    let mut seed = 5u64;
    let mut rnd = |n: u64| {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        (seed >> 33) % n
    };
    let mut mem = AgentMemory::new();
    let (mut short, mut long): (Vec<String>, Option<String>) = (Vec::new(), None);
    for i in 0..500 {
        if rnd(3) == 0 {
            assert_eq!(mem.commit("k"), !short.is_empty());
            long = short.pop().or(long);
            short.clear();
        } else if rnd(7) == 0 {
            mem.decay(true, 1.0, 0.0);
            short.clear();
        } else {
            mem.observe("k", &i.to_string());
            short.push(i.to_string());
        }
        let want = short.last().or(long.as_ref()).map(String::as_str);
        assert_eq!(mem.recall("k").map(|r| r.0), want, "step {i}");
        assert!(mem.long_term.len() <= 1);
    }
}

#[test]
fn nan_fitness_ranks_last_and_ties_go_by_id() {
    for _ in 0..30 {
        let mut pool = AgentPool::new();
        for (id, f) in [(4, f64::NAN), (2, 1.0), (3, 1.0), (1, 0.0), (5, f64::NAN)] {
            let mut a = Agent::new(id);
            a.fitness = f;
            pool.add(a);
        }
        assert_eq!(pool.ranked(), [2, 3, 1, 4, 5]);
        assert_eq!(pool.ids(), [1, 2, 3, 4, 5]);
    }
}

#[test]
fn a_nan_decay_does_not_wipe_long_term_memory() {
    for (factor, min) in [(f64::NAN, 0.1), (0.5, f64::NAN), (-1.0, 0.1)] {
        let mut mem = AgentMemory::new();
        mem.observe("k", "v");
        mem.commit("k");
        mem.decay(false, factor, min);
        assert_eq!(mem.recall("k"), Some(("v", 1.0)));
    }
}
