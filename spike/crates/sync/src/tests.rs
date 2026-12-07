//! Convergence: two devices and a server, skewed clocks, random delivery.
use super::mem::MemStore;
use super::*;
use proptest::prelude::*;

#[derive(Clone, Debug)]
enum Act {
    /// device d does a local edit with its own skewed clock
    Edit { d: usize, task: u8, set: FieldValue, origin: Origin },
    /// device d pushes its unsent ops
    Push { d: usize },
    /// device d pulls from the server
    Pull { d: usize },
    /// the server's model engine sets a value
    Engine { task: u8, title: String },
    Tick { ms: u64 },
}

fn act() -> impl Strategy<Value = Act> {
    let set = prop_oneof![
        "[a-c]{1,2}".prop_map(FieldValue::Title),
        any::<bool>().prop_map(FieldValue::Done),
    ];
    let origin = prop_oneof![Just(Origin::Hand), Just(Origin::Agent)];
    prop_oneof![
        4 => (0..2usize, 0..3u8, set, origin).prop_map(|(d, task, set, origin)| Act::Edit { d, task, set, origin }),
        2 => (0..2usize).prop_map(|d| Act::Push { d }),
        2 => (0..2usize).prop_map(|d| Act::Pull { d }),
        1 => (0..3u8, "[x-z]{1,2}").prop_map(|(task, title)| Act::Engine { task, title }),
        1 => (1..5_000u64).prop_map(|ms| Act::Tick { ms }),
    ]
}

struct Dev { store: MemStore, hlc: Hlc, skew: i64, cursor: i64 }

fn run(acts: Vec<Act>, skews: [i64; 3]) -> (Vec<Task>, Vec<Task>, Vec<Task>) {
    let mut now: u64 = 1_000_000_000;
    let mut srv = MemStore::default(); srv.authority = true;
    let mut srv_hlc = Hlc { node: 99, ..Default::default() };
    let mut devs: Vec<Dev> = (0..2).map(|i| Dev { store: MemStore::default(), hlc: Hlc { node: i as u64 + 1, ..Default::default() }, skew: skews[i], cursor: 0 }).collect();
    let clock = |now: u64, skew: i64| (now as i64 + skew).max(0) as u64;
    let sync_all = |devs: &mut Vec<Dev>, srv: &mut MemStore, srv_hlc: &mut Hlc, now: u64| {
        for d in devs.iter_mut() {
            for op in d.store.unsent().unwrap() {
                *srv_hlc = observe(*srv_hlc, op.hlc, clock(now, skews[2]));
                apply(srv, &op, None).unwrap();
                d.store.mark_sent(&[op.id()]).unwrap();
            }
        }
        for d in devs.iter_mut() {
            for (seq, op) in srv.ops_after(d.cursor, i64::MAX).unwrap() {
                d.hlc = observe(d.hlc, op.hlc, clock(now, d.skew));
                apply(&mut d.store, &op, Some(seq)).unwrap();
                d.store.mark_sent(&[op.id()]).unwrap();
                d.cursor = seq;
            }
        }
    };
    for a in acts {
        match a {
            Act::Tick { ms } => now += ms,
            Act::Edit { d, task, set, origin } => {
                let dev = &mut devs[d];
                dev.hlc = tick(dev.hlc, clock(now, dev.skew));
                let op = Op { task: format!("t{task}"), set, origin, hlc: dev.hlc };
                apply(&mut dev.store, &op, None).unwrap();
            }
            Act::Engine { task, title } => {
                srv_hlc = tick(srv_hlc, clock(now, skews[2]));
                let op = Op { task: format!("t{task}"), set: FieldValue::Title(title), origin: Origin::Engine, hlc: srv_hlc };
                apply(&mut srv, &op, None).unwrap();
            }
            Act::Push { d } => {
                let dev = &mut devs[d];
                for op in dev.store.unsent().unwrap() {
                    srv_hlc = observe(srv_hlc, op.hlc, clock(now, skews[2]));
                    apply(&mut srv, &op, None).unwrap();
                    dev.store.mark_sent(&[op.id()]).unwrap();
                }
            }
            Act::Pull { d } => {
                let dev = &mut devs[d];
                for (seq, op) in srv.ops_after(dev.cursor, i64::MAX).unwrap() {
                    dev.hlc = observe(dev.hlc, op.hlc, clock(now, dev.skew));
                    apply(&mut dev.store, &op, Some(seq)).unwrap();
                    dev.store.mark_sent(&[op.id()]).unwrap();
                    dev.cursor = seq;
                }
            }
        }
    }
    sync_all(&mut devs, &mut srv, &mut srv_hlc, now);
    let a = devs[0].store.tasks().unwrap();
    let b = devs[1].store.tasks().unwrap();
    (a, b, srv.tasks().unwrap())
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(2000))]
    #[test]
    fn converges_under_skewed_clocks(
        acts in prop::collection::vec(act(), 0..60),
        skews in [-3_600_000i64..3_600_000, -3_600_000i64..3_600_000, -3_600_000i64..3_600_000],
    ) {
        let (a, b, s) = run(acts, skews);
        prop_assert_eq!(&a, &s);
        prop_assert_eq!(&b, &s);
    }
}

#[test]
fn hand_beats_a_later_engine_value() {
    let mut s = MemStore::default();
    let hand = Op { task: "t".into(), set: FieldValue::Title("mine".into()), origin: Origin::Hand, hlc: Hlc { ms: 1, counter: 0, node: 1 } };
    let eng = Op { task: "t".into(), set: FieldValue::Title("engine".into()), origin: Origin::Engine, hlc: Hlc { ms: 9_999_999, counter: 0, node: 2 } };
    apply(&mut s, &eng, None).unwrap();
    apply(&mut s, &hand, None).unwrap();
    assert_eq!(s.tasks().unwrap()[0].title, "mine");
}
